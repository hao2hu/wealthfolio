import { invoke } from "#platform";

import type { NewSpendingUnit, NewUnitValuation, SpendingUnit, UnitValuation } from "../types/unit";

export function listUnits(includeArchived = false): Promise<SpendingUnit[]> {
  return invoke("list_units", { includeArchived });
}

export function createUnit(unit: NewSpendingUnit): Promise<SpendingUnit> {
  return invoke("create_unit", { unit });
}

export function createUnitValuation(valuation: NewUnitValuation): Promise<UnitValuation> {
  return invoke("create_unit_valuation", { valuation });
}

export function listUnitValuations(): Promise<UnitValuation[]> {
  return invoke("list_unit_valuations");
}
