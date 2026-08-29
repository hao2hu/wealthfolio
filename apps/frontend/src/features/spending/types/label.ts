export interface SpendingLabel {
  id: string;
  name: string;
  description?: string | null;
  color?: string | null;
  startsOn?: string | null;
  endsOn?: string | null;
  archivedAt?: string | null;
  sourceSystem?: string | null;
  sourceRecordId?: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface NewSpendingLabel {
  id?: string | null;
  name: string;
  description?: string | null;
  color?: string | null;
  startsOn?: string | null;
  endsOn?: string | null;
  sourceSystem?: string | null;
  sourceRecordId?: string | null;
}

export type SpendingLabelAssignmentSource = "manual" | "import" | "rule" | "ai";
export type SpendingLabelReviewState = "proposed" | "confirmed" | "rejected";

export interface SpendingActivityLabel {
  id: string;
  activityId: string;
  labelId: string;
  source: SpendingLabelAssignmentSource;
  confidence?: number | null;
  reviewState: SpendingLabelReviewState;
  createdAt: string;
  updatedAt: string;
}

export interface LabelCategorySpending {
  categoryId: string | null;
  categoryName: string;
  color: string | null;
  amount: number;
  transactionCount: number;
}

export interface LabelSpendingSummary {
  labelId: string;
  labelName: string;
  description?: string | null;
  color?: string | null;
  startsOn?: string | null;
  endsOn?: string | null;
  observedStartDate?: string | null;
  observedEndDate?: string | null;
  totalSpending: number;
  recordCount: number;
  activityCount: number;
  reportingUnit: string;
  additive: false;
  conversionCoverage: import("./report").ConversionCoverage;
  byCategory: Record<string, LabelCategorySpending>;
  dailySpending: Record<string, number>;
}

export interface LabelSummariesRequest {
  labelIds?: string[] | null;
  startDate?: string | null;
  endDate?: string | null;
  reportingUnit?: string | null;
  datedOnly?: boolean;
}
