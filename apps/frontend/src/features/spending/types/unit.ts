export type UnitKind = "fiat" | "custom_currency" | "reward";
export type UnitValuationSource = "market" | "manual" | "import";

export interface SpendingUnit {
  code: string;
  name: string;
  symbol?: string | null;
  kind: UnitKind;
  decimalPlaces: number;
  valuationUnitCode?: string | null;
  includeInNetWorth: boolean;
  needsReview: boolean;
  archivedAt?: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface NewSpendingUnit {
  code: string;
  name: string;
  symbol?: string | null;
  kind: UnitKind;
  decimalPlaces: number;
  valuationUnitCode?: string | null;
  includeInNetWorth: boolean;
}

export interface NewUnitValuation {
  id?: string | null;
  fromUnitCode: string;
  toUnitCode: string;
  rate: string;
  effectiveAt: string;
  source: UnitValuationSource;
  sourceRecordId?: string | null;
}

export interface UnitValuation extends Omit<NewUnitValuation, "id"> {
  id: string;
  createdAt: string;
  updatedAt: string;
}
