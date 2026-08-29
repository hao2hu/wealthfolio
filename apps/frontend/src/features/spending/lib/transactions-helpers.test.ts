import { describe, expect, it } from "vitest";

import type { CashActivity, SpendingTransactionSummary } from "../types/cash-activity";
import {
  getTransactionTextDisplay,
  getTransferLinkStatus,
  isTransferCashActivity,
  mergeSpendingTransactionSummaries,
  toRecordRows,
  toRowVM,
  toTransactionRows,
} from "./transactions-helpers";

function cashActivity(overrides: Partial<CashActivity>): CashActivity {
  return {
    id: "activity-1",
    activityType: "WITHDRAWAL",
    activityDate: "2026-01-01T00:00:00.000Z",
    accountId: "account-1",
    amount: "100",
    currency: "USD",
    cashFlowBucket: "neutral",
    assignments: [],
    splits: [],
    isUserModified: false,
    needsReview: false,
    status: "POSTED",
    createdAt: "2026-01-01T00:00:00.000Z",
    updatedAt: "2026-01-01T00:00:00.000Z",
    ...overrides,
  } as CashActivity;
}

describe("spending transaction helpers", () => {
  it("treats activity type overrides as transfer rows", () => {
    const activity = cashActivity({
      activityTypeOverride: "TRANSFER_OUT",
      transferLinkStatus: "unlinked",
    });

    expect(isTransferCashActivity(activity)).toBe(true);
    expect(getTransferLinkStatus(activity)).toBe("unlinked");
  });

  it("does not expose transfer link status for non-transfer effective types", () => {
    expect(getTransferLinkStatus(cashActivity({ sourceGroupId: "group-1" }))).toBeNull();
  });

  it("prefers split display state over a single category assignment", () => {
    const activity = cashActivity({
      cashFlowBucket: "spending",
      assignments: [
        {
          id: "assignment-1",
          activityId: "activity-1",
          taxonomyId: "spending_categories",
          categoryId: "groceries",
          weight: 10_000,
          source: "manual",
          createdAt: "2026-01-01T00:00:00.000Z",
          updatedAt: "2026-01-01T00:00:00.000Z",
        },
      ],
      splits: [
        {
          id: "split-1",
          activityId: "activity-1",
          taxonomyId: "spending_categories",
          categoryId: "groceries",
          amount: "80.00",
          note: null,
          sortOrder: 0,
          createdAt: "2026-01-01T00:00:00.000Z",
          updatedAt: "2026-01-01T00:00:00.000Z",
        },
        {
          id: "split-2",
          activityId: "activity-1",
          taxonomyId: "spending_categories",
          categoryId: "household",
          amount: "40.00",
          note: null,
          sortOrder: 1,
          createdAt: "2026-01-01T00:00:00.000Z",
          updatedAt: "2026-01-01T00:00:00.000Z",
        },
      ],
    });

    const row = toRowVM(
      activity,
      new Map([
        [
          "groceries",
          {
            id: "groceries",
            taxonomyId: "spending_categories",
            name: "Groceries",
            key: "groceries",
            color: "#4385be",
            sortOrder: 1,
            createdAt: "2026-01-01T00:00:00.000Z",
            updatedAt: "2026-01-01T00:00:00.000Z",
          },
        ],
      ]),
    );

    expect(row.category).toBeNull();
    expect(row.splitCount).toBe(2);
  });

  it("renders a composite spending record as one row with all loaded activities", () => {
    const record = {
      id: "record-1",
      occurredAt: "2026-01-01T00:00:00.000Z",
      reviewState: "confirmed" as const,
      activityRole: "transfer_out" as const,
      activityCount: 2,
    };
    const outgoing = cashActivity({
      id: "outgoing",
      accountId: "checking",
      spendingRecord: record,
    });
    const incoming = cashActivity({
      id: "incoming",
      accountId: "savings",
      spendingRecord: { ...record, activityRole: "transfer_in" },
    });

    const rows = toRecordRows([outgoing, incoming], new Map());

    expect(rows).toHaveLength(1);
    expect(rows[0].activityIds).toEqual(["outgoing", "incoming"]);
    expect(rows[0].activities.map((activity) => activity.accountId)).toEqual([
      "checking",
      "savings",
    ]);
  });

  it("keeps merchant, name, and notes structurally separate", () => {
    const transaction: SpendingTransactionSummary = {
      id: "record-1",
      occurredAt: "2026-01-01T00:00:00.000Z",
      reviewState: "confirmed",
      merchantName: "Sample Cafe",
      title: "Lunch",
      memo: "Met Alex",
      originalDescription: "SAMPLE CAFE #42",
      activities: [cashActivity({})],
    };

    expect(getTransactionTextDisplay(transaction)).toEqual({
      merchant: "Sample Cafe",
      name: "Lunch",
      notes: "Met Alex",
      notesAreOriginalDescription: false,
    });
    const rows = toTransactionRows([transaction], new Map());
    expect(rows).toHaveLength(1);
    expect(rows[0].transaction).toBe(transaction);
  });

  it("labels original descriptions as a legacy notes fallback", () => {
    const transaction: SpendingTransactionSummary = {
      id: "record-1",
      occurredAt: "2026-01-01T00:00:00.000Z",
      reviewState: "confirmed",
      originalDescription: "Imported provider text",
      activities: [cashActivity({})],
    };

    expect(getTransactionTextDisplay(transaction)).toEqual({
      merchant: null,
      name: null,
      notes: "Imported provider text",
      notesAreOriginalDescription: true,
    });
  });

  it("keeps the raw import out of notes once structured text is available", () => {
    const transaction: SpendingTransactionSummary = {
      id: "record-1",
      occurredAt: "2026-01-01T00:00:00.000Z",
      reviewState: "confirmed",
      merchantName: "Sample Cafe",
      title: "Lunch",
      originalDescription: "Lunch | Sample Cafe | Source key: source-1",
      activities: [cashActivity({})],
    };

    expect(getTransactionTextDisplay(transaction)).toEqual({
      merchant: "Sample Cafe",
      name: "Lunch",
      notes: null,
      notesAreOriginalDescription: false,
    });
  });

  it("merges a composite transaction split across API pages", () => {
    const first: SpendingTransactionSummary = {
      id: "record-1",
      occurredAt: "2026-01-01T00:00:00.000Z",
      reviewState: "confirmed",
      activities: [cashActivity({ id: "activity-1" })],
    };
    const second: SpendingTransactionSummary = {
      ...first,
      activities: [cashActivity({ id: "activity-2" })],
    };

    const merged = mergeSpendingTransactionSummaries([first, second]);

    expect(merged).toHaveLength(1);
    expect(merged[0].activities.map((activity) => activity.id)).toEqual([
      "activity-1",
      "activity-2",
    ]);
  });
});
