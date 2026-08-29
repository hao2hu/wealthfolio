import { render, screen } from "@/test/render";
import type { ComponentProps } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import {
  QuerySpendingToolUIContent,
  UpcomingSpendingSchedulesToolUIContent,
} from "./spending-read-tool-uis";

const privacy = vi.hoisted(() => ({ hidden: false }));

vi.mock("@/hooks/use-balance-privacy", () => ({
  useBalancePrivacy: () => ({ isBalanceHidden: privacy.hidden }),
}));

const commonProps = {
  argsText: "",
  status: { type: "complete" } as const,
  toolCallId: "tool-call-1",
  type: "tool-call" as const,
  addResult: vi.fn(),
  resume: vi.fn(),
};

const spendingResult = {
  semanticVersion: "spending_facts_v1",
  reportingUnit: "CAD",
  overall: { netSpending: "12.3456", transactionCount: 1, activityCount: 2 },
  coverage: {
    coverageRatio: 0.5,
    excludedActivityCount: 1,
    missingConversions: ["POINT->CAD"],
  },
};

describe("spending read tool UIs", () => {
  beforeEach(() => {
    privacy.hidden = false;
  });

  it("renders a compact semantic-query result without exposing amounts", () => {
    render(
      <QuerySpendingToolUIContent
        {...commonProps}
        args={{ from: "2026-08-01", to: "2026-08-31", displayMode: "compact" }}
        result={spendingResult}
        toolName="query_spending"
      />,
    );

    expect(screen.getByText("Spending report loaded")).toBeInTheDocument();
    expect(screen.queryByText(/12\.3456/)).not.toBeInTheDocument();
  });

  it("shows semantic counts and coverage while honoring balance privacy", () => {
    privacy.hidden = true;
    render(
      <QuerySpendingToolUIContent
        {...commonProps}
        args={{ from: "2026-08-01", to: "2026-08-31" }}
        result={spendingResult}
        toolName="query_spending"
      />,
    );

    expect(screen.getByText("•••••• CAD")).toBeInTheDocument();
    expect(screen.getByText(/Conversion coverage 50%/)).toBeInTheDocument();
    expect(screen.getByText(/POINT->CAD/)).toBeInTheDocument();
  });

  it("renders upcoming schedules in compact and full modes", () => {
    const result = [
      {
        id: "schedule-1",
        name: "Rent",
        status: "active",
        nextOccurrence: "2026-09-01",
        needsReview: false,
        amounts: [{ amount: "1250.25", unit: "CAD" }],
      },
    ];
    const props = {
      ...commonProps,
      args: {},
      result,
      toolName: "list_upcoming_spending_schedules" as const,
    } satisfies ComponentProps<typeof UpcomingSpendingSchedulesToolUIContent>;
    const { rerender } = render(
      <UpcomingSpendingSchedulesToolUIContent {...props} args={{ displayMode: "compact" }} />,
    );

    expect(screen.getByText("1 recurring schedules loaded")).toBeInTheDocument();
    expect(screen.queryByText("1250.25 CAD")).not.toBeInTheDocument();

    rerender(<UpcomingSpendingSchedulesToolUIContent {...props} args={{}} />);
    expect(screen.getByText("1250.25 CAD")).toBeInTheDocument();
    expect(screen.getByText("Next: 2026-09-01")).toBeInTheDocument();
  });
});
