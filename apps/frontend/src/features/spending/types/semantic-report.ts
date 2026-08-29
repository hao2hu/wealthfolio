export type SpendingMetric =
  | "grossSpending"
  | "refunds"
  | "netSpending"
  | "income"
  | "savingTransfers"
  | "internalTransfers"
  | "fees"
  | "transactionCount"
  | "activityCount";

export type SpendingDimension =
  | "day"
  | "week"
  | "month"
  | "year"
  | "account"
  | "accountType"
  | "merchant"
  | "category"
  | "label"
  | "schedule"
  | "nativeUnit"
  | "status";

export interface SpendingQueryFilters {
  accountIds?: string[];
  categoryIds?: string[];
  labelIds?: string[];
  merchantIds?: string[];
  scheduleIds?: string[];
  statuses?: ("POSTED" | "PENDING" | "DRAFT" | "VOID")[];
}

export interface SpendingQueryRequest {
  period: { from: string; to: string; dateBasis?: "occurred" };
  filters?: SpendingQueryFilters;
  metrics?: SpendingMetric[];
  groupBy?: SpendingDimension[];
  reportingUnit: string;
  timezone?: string;
}

export interface SpendingMetricValues {
  grossSpending: number;
  refunds: number;
  netSpending: number;
  income: number;
  savingTransfers: number;
  internalTransfers: number;
  fees: number;
  transactionCount: number;
  activityCount: number;
}

export interface SpendingQueryGroup {
  key: string;
  label: string;
  additive: boolean;
  values: SpendingMetricValues;
  recordIds: string[];
}

export interface SpendingQueryResponse {
  semanticVersion: "spending_facts_v1";
  appliedPeriod: SpendingQueryRequest["period"];
  appliedFilters: SpendingQueryFilters;
  timezone: string;
  reportingUnit: string;
  fxAsOfPolicy: string;
  selectedMetrics: SpendingMetric[];
  groupBy: SpendingDimension[];
  overall: SpendingMetricValues;
  recordIds: string[];
  groups: SpendingQueryGroup[];
  coverage: {
    reportingUnit: string;
    includedActivityCount: number;
    excludedActivityCount: number;
    coverageRatio: number;
    missingConversions: string[];
    nativeExcludedTotals: Record<string, number>;
  };
  uncategorizedActivityCount: number;
  unreviewedRecordCount: number;
  dataAsOf: string;
}
