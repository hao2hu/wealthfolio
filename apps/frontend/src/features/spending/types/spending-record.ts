export type SpendingRecordReviewState = "confirmed" | "needs_review";
export type SpendingRecordActivityRole =
  | "payment"
  | "receipt"
  | "fee"
  | "tax"
  | "discount"
  | "reward"
  | "receivable"
  | "payable"
  | "transfer_out"
  | "transfer_in";
export type SpendingRecordLinkType =
  | "refund_of"
  | "reimbursement_of"
  | "repayment_of"
  | "adjustment_of";
export type SpendingRecordMetadataSource = "manual" | "import" | "rule" | "ai";

export interface SpendingRecord {
  id: string;
  title?: string | null;
  originalDescription?: string | null;
  memo?: string | null;
  occurredAt: string;
  sourceSystem?: string | null;
  sourceScope?: string | null;
  sourceRecordId?: string | null;
  importRunId?: string | null;
  reviewState: SpendingRecordReviewState;
  createdAt: string;
  updatedAt: string;
  merchantId?: string | null;
}

export interface SpendingRecordActivity {
  activityId: string;
  recordId: string;
  role: SpendingRecordActivityRole;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface SpendingRecordDetail {
  record: SpendingRecord;
  activities: SpendingRecordActivity[];
  merchant?: SpendingMerchant | null;
}

export interface NewSpendingRecord {
  id?: string | null;
  title?: string | null;
  originalDescription?: string | null;
  memo?: string | null;
  occurredAt: string;
  sourceSystem?: string | null;
  sourceScope?: string | null;
  sourceRecordId?: string | null;
  importRunId?: string | null;
  reviewState: SpendingRecordReviewState;
  merchantId?: string | null;
  activities: {
    activityId: string;
    role: SpendingRecordActivityRole;
    sortOrder?: number | null;
  }[];
}

export interface UpdateSpendingRecord {
  title?: string | null;
  memo?: string | null;
  occurredAt?: string;
  reviewState?: SpendingRecordReviewState;
}

export interface SpendingMerchant {
  id: string;
  canonicalName: string;
  defaultCategoryId?: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface SpendingMerchantAlias {
  id: string;
  normalizedAlias: string;
  source: SpendingRecordMetadataSource;
  merchantId: string;
  createdAt: string;
  updatedAt: string;
}

export interface SpendingRecordLink {
  id: string;
  fromRecordId: string;
  toRecordId: string;
  relationshipType: SpendingRecordLinkType;
  source: SpendingRecordMetadataSource;
  createdAt: string;
  updatedAt: string;
}
