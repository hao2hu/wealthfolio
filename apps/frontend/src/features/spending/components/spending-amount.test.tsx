import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { FormattingProvider } from "@wealthfolio/ui";

import type { CashActivity } from "../types/cash-activity";
import type { SpendingUnit } from "../types/unit";
import { SpendingAmount, TransactionNativeAmounts } from "./spending-amount";

const pointUnit: SpendingUnit = {
  code: "POINT",
  name: "Representative Points",
  symbol: "pt",
  kind: "reward",
  decimalPlaces: 4,
  valuationUnitCode: "CAD",
  includeInNetWorth: false,
  needsReview: false,
  createdAt: "2026-08-01T00:00:00Z",
  updatedAt: "2026-08-01T00:00:00Z",
};

function activity(
  id: string,
  amount: string,
  currency: string,
  cashFlowBucket: CashActivity["cashFlowBucket"],
): CashActivity {
  return {
    id,
    accountId: `account-${id}`,
    activityType: "WITHDRAWAL",
    status: "POSTED",
    activityDate: "2026-08-01T00:00:00Z",
    amount,
    currency,
    isUserModified: false,
    needsReview: false,
    createdAt: "2026-08-01T00:00:00Z",
    updatedAt: "2026-08-01T00:00:00Z",
    cashFlowBucket,
    cashFlowKind: "expense",
    assignments: [],
    splits: [],
  };
}

describe("SpendingAmount", () => {
  it("uses registered custom-unit display precision without changing the value", () => {
    render(
      <FormattingProvider locale="en-US">
        <SpendingAmount value={123.45678901} currency="POINT" unit={pointUnit} />
      </FormattingProvider>,
    );

    expect(screen.getByTitle("Representative Points (POINT)")).toHaveTextContent("123.4568 pt");
  });

  it("shows each native leg instead of inventing a mixed-unit parent total", () => {
    render(
      <FormattingProvider locale="en-US">
        <TransactionNativeAmounts
          activities={[
            activity("cash", "10", "CAD", "spending"),
            activity("reward", "20", "POINT", "spending"),
          ]}
          accounts={[]}
          unitsByCode={new Map([["POINT", pointUnit]])}
        />
      </FormattingProvider>,
    );

    expect(screen.getByText("CA$10.00").parentElement).toHaveTextContent("-CA$10.00");
    expect(screen.getByText("20.0000 pt").parentElement).toHaveTextContent("-20.0000 pt");
    expect(screen.queryByText(/30/)).not.toBeInTheDocument();
  });
});
