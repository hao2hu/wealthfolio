import { describe, expect, it } from "vitest";

import type { Account } from "@/lib/types";

import type { CashActivity } from "../types/cash-activity";
import { summarizeNativeCashFlow } from "./native-cash-flow";

function activity(overrides: Partial<CashActivity>): CashActivity {
  return {
    id: "activity",
    accountId: "cash",
    activityType: "WITHDRAWAL",
    status: "POSTED",
    activityDate: "2026-08-29T12:00:00.000Z",
    amount: "0",
    currency: "CAD",
    isUserModified: false,
    needsReview: false,
    createdAt: "2026-08-29T12:00:00.000Z",
    updatedAt: "2026-08-29T12:00:00.000Z",
    cashFlowBucket: "spending",
    cashFlowKind: "expense",
    assignments: [],
    splits: [],
    ...overrides,
  } as CashActivity;
}

const accounts = [
  {
    id: "cash",
    name: "Cash",
    accountType: "CASH",
    currency: "CAD",
  },
] as Account[];

describe("summarizeNativeCashFlow", () => {
  it("keeps native currencies separate and excludes neutral transfers", () => {
    const result = summarizeNativeCashFlow(
      [
        activity({ amount: "12.50" }),
        activity({
          id: "refund",
          activityType: "CREDIT",
          subtype: "REFUND",
          amount: "2.50",
        }),
        activity({
          id: "income",
          activityType: "DEPOSIT",
          cashFlowBucket: "income",
          cashFlowKind: "income",
          amount: "20",
          currency: "USD",
        }),
        activity({
          id: "transfer",
          activityType: "TRANSFER_OUT",
          cashFlowBucket: "neutral",
          cashFlowKind: "internal_transfer",
          amount: "100",
        }),
      ],
      accounts,
    );

    expect(result.totals).toEqual([
      { currency: "CAD", inflow: 2.5, outflow: 12.5, net: -10, activityCount: 3 },
      { currency: "USD", inflow: 20, outflow: 0, net: 20, activityCount: 1 },
    ]);
  });

  it("reports missing account-currency conversion inputs", () => {
    const result = summarizeNativeCashFlow(
      [
        activity({ currency: "USD", amount: "10" }),
        activity({ id: "covered", currency: "USD", amount: "5", fxRate: "1.36" }),
      ],
      accounts,
    );

    expect(result.conversionNeededCount).toBe(2);
    expect(result.missingFxCount).toBe(1);
  });
});
