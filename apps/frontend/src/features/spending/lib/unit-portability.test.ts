import { describe, expect, it } from "vitest";

import type { SpendingUnit, UnitValuation } from "../types/unit";
import {
  buildUnitRegistryBundle,
  parseUnitRegistryBundle,
  planUnitRegistryImport,
} from "./unit-portability";

const cad: SpendingUnit = {
  code: "CAD",
  name: "Canadian Dollar",
  symbol: "$",
  kind: "fiat",
  decimalPlaces: 2,
  valuationUnitCode: null,
  includeInNetWorth: true,
  needsReview: false,
  createdAt: "2026-08-01T00:00:00Z",
  updatedAt: "2026-08-01T00:00:00Z",
};
const point: SpendingUnit = {
  ...cad,
  code: "POINT",
  name: "Representative Points",
  symbol: "pt",
  kind: "reward",
  decimalPlaces: 4,
  valuationUnitCode: "CAD",
  includeInNetWorth: false,
};
const valuation: UnitValuation = {
  id: "valuation-point-cad",
  fromUnitCode: "POINT",
  toUnitCode: "CAD",
  rate: "0.01234567",
  effectiveAt: "2026-08-01T00:00:00Z",
  source: "import",
  sourceRecordId: "source-valuation-1",
  createdAt: "2026-08-01T00:00:00Z",
  updatedAt: "2026-08-01T00:00:00Z",
};

describe("unit registry portability", () => {
  it("round-trips exact definitions and valuations without audit timestamps", () => {
    const exported = buildUnitRegistryBundle([cad, point], [valuation]);
    const parsed = parseUnitRegistryBundle(JSON.stringify(exported));

    expect(parsed.units).toHaveLength(2);
    expect(parsed.units[1]).toMatchObject({
      code: "POINT",
      decimalPlaces: 4,
      valuationUnitCode: "CAD",
      includeInNetWorth: false,
    });
    expect(parsed.valuations[0]).toMatchObject({
      rate: "0.01234567",
      source: "import",
      sourceRecordId: "source-valuation-1",
    });
    expect(JSON.stringify(exported)).not.toContain("createdAt");
  });

  it("plans retry-safe creates and orders valuation-unit dependencies", () => {
    const bundle = parseUnitRegistryBundle(
      JSON.stringify(buildUnitRegistryBundle([point, cad], [valuation])),
    );
    const plan = planUnitRegistryImport(bundle, [cad], []);

    expect(plan.matchedUnitCount).toBe(1);
    expect(plan.unitsToCreate.map((unit) => unit.code)).toEqual(["POINT"]);
    expect(plan.valuationsToCreate).toHaveLength(1);

    const retry = planUnitRegistryImport(bundle, [cad, point], [valuation]);
    expect(retry.unitsToCreate).toEqual([]);
    expect(retry.valuationsToCreate).toEqual([]);
    expect(retry.matchedUnitCount).toBe(2);
    expect(retry.matchedValuationCount).toBe(1);
  });

  it("rejects duplicate codes, self-valuations, and missing endpoints", () => {
    expect(() =>
      parseUnitRegistryBundle(JSON.stringify({ version: 1, units: [cad, cad], valuations: [] })),
    ).toThrow();
    expect(() =>
      parseUnitRegistryBundle(
        JSON.stringify({
          version: 1,
          units: [cad],
          valuations: [{ ...valuation, fromUnitCode: "CAD", toUnitCode: "CAD" }],
        }),
      ),
    ).toThrow();
    expect(() =>
      planUnitRegistryImport(
        parseUnitRegistryBundle(
          JSON.stringify({
            version: 1,
            units: [cad],
            valuations: [{ ...valuation, fromUnitCode: "MISSING" }],
          }),
        ),
        [],
        [],
      ),
    ).toThrow(/missing unit/i);
  });

  it("rejects stable identities whose stored definition conflicts", () => {
    const bundle = parseUnitRegistryBundle(
      JSON.stringify(buildUnitRegistryBundle([cad, point], [valuation])),
    );
    expect(() =>
      planUnitRegistryImport(bundle, [{ ...cad, decimalPlaces: 3 }, point], [valuation]),
    ).toThrow(/different definition/i);
    expect(() =>
      planUnitRegistryImport(bundle, [cad, point], [{ ...valuation, rate: "0.02" }]),
    ).toThrow(/different values/i);
  });
});
