import type { TaxonomyCategory } from "@/lib/types";

import {
  getActivitySpendingAmount,
  getEffectiveCashActivityType,
  isCashActivityIncome,
} from "./constants";
import type {
  ActivitySplit,
  ActivityTaxonomyAssignment,
  CashActivity,
  SpendingTransactionSummary,
  TransferLinkStatus,
} from "../types/cash-activity";

/** Stable sorted Set→array used in React Query keys (insertion order is unstable). */
export function stableArr(s: Set<string>): string[] | undefined {
  if (s.size === 0) return undefined;
  return [...s].sort();
}

/** "transaction" / "transactions" given a count. */
export function pluralizeTransaction(n: number): string {
  return n === 1 ? "transaction" : "transactions";
}
export function pluralizeActivity(n: number): string {
  return n === 1 ? "activity" : "activities";
}

const SPENDING_TAXONOMY = "spending_categories";
const INCOME_TAXONOMY = "income_sources";
const SAVINGS_TAXONOMY = "savings_categories";

/**
 * View-model for a transaction row. Pulls the (single) activity-scope assignment
 * + its category metadata into a flat shape that the row component can render
 * without re-doing lookups.
 */
export interface TransactionRowVM {
  transaction: SpendingTransactionSummary;
  activity: CashActivity;
  /** Activities currently loaded for the same human-facing spending record. */
  activities: CashActivity[];
  /** Stable selection/action targets for the loaded record members. */
  activityIds: string[];
  category: {
    assignmentId: string;
    taxonomyId: string;
    id: string;
    name: string;
    color: string | null;
    parentName: string | null;
  } | null;
  splitCount: number;
  needsReview: boolean;
}

function transactionFromActivity(item: CashActivity): SpendingTransactionSummary {
  const record = item.spendingRecord;
  return {
    id: record?.id ?? item.id,
    title: record?.title ?? null,
    originalDescription: record?.originalDescription ?? item.notes ?? null,
    memo: record?.memo ?? null,
    occurredAt: record?.occurredAt ?? item.activityDate,
    reviewState: record?.reviewState ?? (item.needsReview ? "needs_review" : "confirmed"),
    merchantId: record?.merchantId ?? null,
    merchantName: record?.merchantName ?? null,
    sourceSystem: record?.sourceSystem ?? item.sourceSystem ?? null,
    sourceScope: record?.sourceScope ?? item.accountId,
    sourceRecordId: record?.sourceRecordId ?? item.sourceRecordId ?? null,
    activities: [item],
  };
}

/** Amount sign + flow classification shared by the desktop row and mobile card. */
export interface TransactionDisplay {
  isOutflow: boolean;
  isIncome: boolean;
  isSaving: boolean;
  isRefund: boolean;
  isNeutral: boolean;
  /** "-" for outflow, "+" for income/refund, "" for neutral. */
  sign: string;
  /** Absolute-safe parsed amount (0 when unparseable). */
  safeAmount: number;
}

export interface TransactionTextDisplay {
  merchant: string | null;
  name: string | null;
  notes: string | null;
  notesAreOriginalDescription: boolean;
}

function nonblank(value: string | null | undefined): string | null {
  const trimmed = value?.trim();
  return trimmed ? trimmed : null;
}

export function getTransactionTextDisplay(
  transaction: SpendingTransactionSummary,
): TransactionTextDisplay {
  const merchant = nonblank(transaction.merchantName);
  const name = nonblank(transaction.title);
  const memo = nonblank(transaction.memo);
  const originalDescription = nonblank(transaction.originalDescription);
  const usesOriginalDescriptionFallback = memo === null && merchant === null && name === null;
  const notes = memo ?? (usesOriginalDescriptionFallback ? originalDescription : null);

  return {
    merchant,
    name,
    notes: notes === merchant || notes === name ? null : notes,
    notesAreOriginalDescription: usesOriginalDescriptionFallback && originalDescription !== null,
  };
}

export function isTransferCashActivity(activity: {
  activityType: string;
  activityTypeOverride?: string | null;
}): boolean {
  const activityType = getEffectiveCashActivityType(activity);
  return activityType === "TRANSFER_IN" || activityType === "TRANSFER_OUT";
}

export function getTransferLinkStatus(activity: CashActivity): TransferLinkStatus | null {
  if (!isTransferCashActivity(activity)) {
    return null;
  }
  return activity.transferLinkStatus ?? (activity.sourceGroupId ? "linked" : "unlinked");
}

export function getTransactionDisplay(
  activity: CashActivity,
  accountType: string | undefined,
): TransactionDisplay {
  if (activity.cashFlowBucket) {
    const amount = parseFloat(activity.amount ?? "0");
    const safeAmount = Number.isFinite(amount) ? amount : 0;
    const spendingAmount = getActivitySpendingAmount(activity, accountType);
    const isIncome = activity.cashFlowBucket === "income";
    const isSaving = activity.cashFlowBucket === "saving";
    const isOutflow = isSaving || (activity.cashFlowBucket === "spending" && spendingAmount > 0);
    const isNeutral = activity.cashFlowBucket === "neutral";
    const isRefund = activity.cashFlowBucket === "spending" && spendingAmount < 0;
    const sign = isOutflow ? "-" : isIncome || isRefund ? "+" : "";
    return { isOutflow, isIncome, isSaving, isRefund, isNeutral, sign, safeAmount };
  }

  const spendingAmount = getActivitySpendingAmount(activity, accountType);
  const isOutflow = spendingAmount > 0;
  const activityType = getEffectiveCashActivityType(activity);
  const isInternalTransfer = !!activity.sourceGroupId && isTransferCashActivity(activity);
  const isIncome =
    !isInternalTransfer && isCashActivityIncome(activityType, accountType, activity.subtype);
  const isSaving = false;
  const isRefund = spendingAmount < 0;
  const isNeutral = !isOutflow && !isIncome && !isRefund;
  const sign = isOutflow ? "-" : isIncome || isRefund ? "+" : "";
  const amount = parseFloat(activity.amount ?? "0");
  const safeAmount = Number.isFinite(amount) ? amount : 0;
  return { isOutflow, isIncome, isSaving, isRefund, isNeutral, sign, safeAmount };
}

export function toRowVM(
  item: CashActivity,
  allCategories: Map<string, TaxonomyCategory>,
): TransactionRowVM {
  const expectedTaxonomy =
    item.cashFlowBucket === "income"
      ? INCOME_TAXONOMY
      : item.cashFlowBucket === "saving"
        ? SAVINGS_TAXONOMY
        : item.cashFlowBucket === "spending"
          ? SPENDING_TAXONOMY
          : null;
  const asg = expectedTaxonomy
    ? (item.assignments ?? []).find(
        (x: ActivityTaxonomyAssignment) => x.taxonomyId === expectedTaxonomy,
      )
    : undefined;
  const splits = expectedTaxonomy
    ? (item.splits ?? []).filter((x: ActivitySplit) => x.taxonomyId === expectedTaxonomy)
    : [];
  const cat = asg ? allCategories.get(asg.categoryId) : undefined;
  const parent = cat?.parentId ? allCategories.get(cat.parentId) : undefined;

  return {
    transaction: transactionFromActivity(item),
    activity: item,
    activities: [item],
    activityIds: [item.id],
    category:
      splits.length === 0 && asg && cat
        ? {
            assignmentId: asg.id,
            taxonomyId: asg.taxonomyId,
            id: cat.id,
            name: cat.name,
            color: cat.color ?? null,
            parentName: parent?.name ?? null,
          }
        : null,
    splitCount: splits.length,
    needsReview: item.needsReview,
  };
}

/** Convert backend-assembled transactions to row view models without regrouping Activities. */
export function toTransactionRows(
  transactions: SpendingTransactionSummary[],
  allCategories: Map<string, TaxonomyCategory>,
): TransactionRowVM[] {
  return transactions.flatMap((transaction) => {
    const primary = transaction.activities[0];
    if (!primary) return [];
    const row = toRowVM(primary, allCategories);
    row.transaction = transaction;
    row.activities = transaction.activities;
    row.activityIds = transaction.activities.map((activity) => activity.id);
    row.needsReview =
      transaction.reviewState === "needs_review" ||
      transaction.activities.some((activity) => activity.needsReview);
    return [row];
  });
}

/** Merge record summaries from Activity-paginated API pages without splitting a transaction. */
export function mergeSpendingTransactionSummaries(
  transactions: SpendingTransactionSummary[],
): SpendingTransactionSummary[] {
  const byId = new Map<string, SpendingTransactionSummary>();

  transactions.forEach((transaction) => {
    const existing = byId.get(transaction.id);
    if (!existing) {
      byId.set(transaction.id, { ...transaction, activities: [...transaction.activities] });
      return;
    }

    const existingActivityIds = new Set(existing.activities.map((activity) => activity.id));
    transaction.activities.forEach((activity) => {
      if (!existingActivityIds.has(activity.id)) {
        existing.activities.push(activity);
        existingActivityIds.add(activity.id);
      }
    });
  });

  return [...byId.values()];
}

/**
 * Collapse activity search results into one row per canonical SpendingRecord.
 * Singleton activities without record context remain independent rows.
 */
export function toRecordRows(
  items: CashActivity[],
  allCategories: Map<string, TaxonomyCategory>,
): TransactionRowVM[] {
  const rows: TransactionRowVM[] = [];
  const rowByRecordId = new Map<string, TransactionRowVM>();

  for (const item of items) {
    const recordId = item.spendingRecord?.id;
    if (!recordId) {
      rows.push(toRowVM(item, allCategories));
      continue;
    }

    const existing = rowByRecordId.get(recordId);
    if (existing) {
      existing.activities.push(item);
      existing.transaction.activities.push(item);
      existing.activityIds.push(item.id);
      existing.needsReview ||= item.needsReview;
      continue;
    }

    const row = toRowVM(item, allCategories);
    rowByRecordId.set(recordId, row);
    rows.push(row);
  }

  return rows;
}
