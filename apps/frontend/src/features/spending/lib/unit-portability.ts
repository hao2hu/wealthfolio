import { z } from "zod";

import type { NewSpendingUnit, NewUnitValuation, SpendingUnit, UnitValuation } from "../types/unit";

const codeSchema = z
  .string()
  .trim()
  .min(1)
  .max(16)
  .regex(/^[A-Za-z0-9_-]+$/);
const exactPositiveDecimal = z
  .string()
  .trim()
  .regex(/^\+?(?:\d+(?:\.\d*)?|\.\d+)$/, "Rate must be an exact decimal string.")
  .refine((value) => Number.isFinite(Number(value)) && Number(value) > 0, "Rate must be positive.");

const unitSchema = z.object({
  code: codeSchema,
  name: z.string().trim().min(1),
  symbol: z.string().nullable().optional(),
  kind: z.enum(["fiat", "custom_currency", "reward"]),
  decimalPlaces: z.number().int().min(0).max(12),
  valuationUnitCode: codeSchema.nullable().optional(),
  includeInNetWorth: z.boolean(),
});

const valuationSchema = z.object({
  id: z.string().trim().min(1).nullable().optional(),
  fromUnitCode: codeSchema,
  toUnitCode: codeSchema,
  rate: exactPositiveDecimal,
  effectiveAt: z.string().datetime({ offset: true }),
  source: z.enum(["market", "manual", "import"]),
  sourceRecordId: z.string().trim().min(1).nullable().optional(),
});

const bundleSchema = z
  .object({
    version: z.literal(1),
    units: z.array(unitSchema),
    valuations: z.array(valuationSchema),
  })
  .superRefine((bundle, context) => {
    const unitCodes = new Set<string>();
    for (const [index, unit] of bundle.units.entries()) {
      const code = unit.code.toUpperCase();
      if (unitCodes.has(code)) {
        context.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["units", index, "code"],
          message: `Duplicate unit code ${code}.`,
        });
      }
      unitCodes.add(code);
      if (unit.valuationUnitCode?.toUpperCase() === code) {
        context.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["units", index, "valuationUnitCode"],
          message: "A unit cannot value itself.",
        });
      }
    }

    const valuationIds = new Set<string>();
    for (const [index, valuation] of bundle.valuations.entries()) {
      if (valuation.fromUnitCode.toUpperCase() === valuation.toUnitCode.toUpperCase()) {
        context.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["valuations", index, "toUnitCode"],
          message: "Valuation endpoints must differ.",
        });
      }
      if (valuation.id && valuationIds.has(valuation.id)) {
        context.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["valuations", index, "id"],
          message: `Duplicate valuation ID ${valuation.id}.`,
        });
      }
      if (valuation.id) valuationIds.add(valuation.id);
    }
  });

export interface UnitRegistryBundle {
  version: 1;
  units: NewSpendingUnit[];
  valuations: NewUnitValuation[];
}

export interface UnitImportPlan {
  unitsToCreate: NewSpendingUnit[];
  valuationsToCreate: NewUnitValuation[];
  matchedUnitCount: number;
  matchedValuationCount: number;
}

export function buildUnitRegistryBundle(
  units: SpendingUnit[],
  valuations: UnitValuation[],
): UnitRegistryBundle {
  return {
    version: 1,
    units: units.map((unit) => ({
      code: unit.code,
      name: unit.name,
      symbol: unit.symbol ?? null,
      kind: unit.kind,
      decimalPlaces: unit.decimalPlaces,
      valuationUnitCode: unit.valuationUnitCode ?? null,
      includeInNetWorth: unit.includeInNetWorth,
    })),
    valuations: valuations.map((valuation) => ({
      id: valuation.id,
      fromUnitCode: valuation.fromUnitCode,
      toUnitCode: valuation.toUnitCode,
      rate: valuation.rate,
      effectiveAt: valuation.effectiveAt,
      source: valuation.source,
      sourceRecordId: valuation.sourceRecordId ?? null,
    })),
  };
}

export function parseUnitRegistryBundle(text: string): UnitRegistryBundle {
  const parsed = bundleSchema.parse(JSON.parse(text));
  return {
    version: 1,
    units: parsed.units.map((unit) => ({
      ...unit,
      code: unit.code.toUpperCase(),
      valuationUnitCode: unit.valuationUnitCode?.toUpperCase() ?? null,
    })),
    valuations: parsed.valuations.map((valuation) => ({
      ...valuation,
      fromUnitCode: valuation.fromUnitCode.toUpperCase(),
      toUnitCode: valuation.toUnitCode.toUpperCase(),
    })),
  };
}

export function planUnitRegistryImport(
  bundle: UnitRegistryBundle,
  existingUnits: SpendingUnit[],
  existingValuations: UnitValuation[],
): UnitImportPlan {
  const existingByCode = new Map(existingUnits.map((unit) => [unit.code.toUpperCase(), unit]));
  for (const unit of bundle.units) {
    const existing = existingByCode.get(unit.code);
    if (existing && !sameUnitDefinition(unit, existing)) {
      throw new Error(`Unit ${unit.code} already exists with a different definition.`);
    }
  }
  const existingCodes = new Set(existingByCode.keys());
  const unitsToCreate = bundle.units.filter((unit) => !existingCodes.has(unit.code));
  const availableCodes = new Set([...existingCodes, ...unitsToCreate.map((unit) => unit.code)]);
  for (const unit of unitsToCreate) {
    if (unit.valuationUnitCode && !availableCodes.has(unit.valuationUnitCode)) {
      throw new Error(
        `Unit ${unit.code} references missing valuation unit ${unit.valuationUnitCode}.`,
      );
    }
  }
  for (const valuation of bundle.valuations) {
    if (!availableCodes.has(valuation.fromUnitCode) || !availableCodes.has(valuation.toUnitCode)) {
      throw new Error(
        `Valuation ${valuation.id ?? valuation.sourceRecordId ?? "without ID"} references a missing unit.`,
      );
    }
  }

  const existingValuationsByKey = new Map(
    existingValuations.map((valuation) => [valuationIdentity(valuation), valuation]),
  );
  for (const valuation of bundle.valuations) {
    const existing = existingValuationsByKey.get(valuationIdentity(valuation));
    if (existing && !sameValuation(valuation, existing)) {
      throw new Error(
        `Valuation ${valuation.id ?? valuation.sourceRecordId ?? "identity"} already exists with different values.`,
      );
    }
  }
  const valuationsToCreate = bundle.valuations.filter(
    (valuation) => !existingValuationsByKey.has(valuationIdentity(valuation)),
  );
  return {
    unitsToCreate: orderUnitsByDependencies(unitsToCreate, existingCodes),
    valuationsToCreate,
    matchedUnitCount: bundle.units.length - unitsToCreate.length,
    matchedValuationCount: bundle.valuations.length - valuationsToCreate.length,
  };
}

function sameUnitDefinition(unit: NewSpendingUnit, existing: SpendingUnit): boolean {
  return (
    unit.name === existing.name &&
    (unit.symbol ?? null) === (existing.symbol ?? null) &&
    unit.kind === existing.kind &&
    unit.decimalPlaces === existing.decimalPlaces &&
    (unit.valuationUnitCode ?? null) === (existing.valuationUnitCode ?? null) &&
    unit.includeInNetWorth === existing.includeInNetWorth
  );
}

function sameValuation(valuation: NewUnitValuation, existing: UnitValuation): boolean {
  return (
    valuation.fromUnitCode === existing.fromUnitCode &&
    valuation.toUnitCode === existing.toUnitCode &&
    valuation.rate === existing.rate &&
    valuation.effectiveAt === existing.effectiveAt &&
    valuation.source === existing.source &&
    (valuation.sourceRecordId ?? null) === (existing.sourceRecordId ?? null)
  );
}

function valuationIdentity(valuation: NewUnitValuation | UnitValuation): string {
  if (valuation.id) return `id:${valuation.id}`;
  if (valuation.sourceRecordId) return `source:${valuation.source}:${valuation.sourceRecordId}`;
  return [
    "value",
    valuation.fromUnitCode,
    valuation.toUnitCode,
    valuation.rate,
    valuation.effectiveAt,
    valuation.source,
  ].join(":");
}

function orderUnitsByDependencies(
  units: NewSpendingUnit[],
  initiallyAvailable: Set<string>,
): NewSpendingUnit[] {
  const available = new Set(initiallyAvailable);
  const remaining = [...units];
  const ordered: NewSpendingUnit[] = [];
  while (remaining.length > 0) {
    const index = remaining.findIndex(
      (unit) => !unit.valuationUnitCode || available.has(unit.valuationUnitCode),
    );
    if (index < 0) {
      throw new Error("Unit valuation targets contain an unresolved dependency cycle.");
    }
    const [unit] = remaining.splice(index, 1);
    ordered.push(unit);
    available.add(unit.code);
  }
  return ordered;
}
