import { fireEvent, render, screen, waitFor } from "@/test/render";
import type { ComponentProps } from "react";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { DraftSpendingScheduleToolUIContent } from "./draft-spending-schedule-tool-ui";

const mocks = vi.hoisted(() => ({
  create: vi.fn(),
  updateToolResult: vi.fn(),
}));

vi.mock("@/adapters", () => ({ updateToolResult: mocks.updateToolResult }));
vi.mock("@/features/spending/hooks/use-spending-schedules", () => ({
  useSpendingScheduleMutations: () => ({
    create: { isPending: false, mutateAsync: mocks.create },
  }),
}));
vi.mock("@/hooks/use-balance-privacy", () => ({
  useBalancePrivacy: () => ({ isBalanceHidden: false }),
}));
vi.mock("../../hooks/use-runtime-context", () => ({
  useRuntimeContext: () => ({ currentThreadId: "thread-1" }),
}));

type Props = ComponentProps<typeof DraftSpendingScheduleToolUIContent>;

function output(isValid = true) {
  return {
    draft: {
      id: null,
      name: "Rent",
      timezone: "America/Vancouver",
      frequency: "monthly" as const,
      interval: 1,
      startDate: "2026-09-01",
      endDate: null,
      template: {
        title: "Rent",
        memo: "Lease",
        activities: [
          {
            accountId: isValid ? "cash-1" : null,
            accountName: isValid ? "Daily Cash" : null,
            activityType: "WITHDRAWAL",
            subtype: null,
            amount: "1250.25",
            currency: "CAD",
            notes: null,
            role: "payment" as const,
            categoryAssignments: [] as [],
          },
        ],
        labelIds: [],
      },
      predecessorId: null,
      sourceSystem: null,
      sourceRecordId: null,
      needsReview: false,
      reviewReason: null,
    },
    validation: {
      isValid,
      missingFields: isValid ? [] : ["activities[0].account"],
      errors: [],
    },
    availableAccounts: [{ id: "cash-1", name: "Daily Cash", currency: "CAD" }],
    confirmationRequired: true as const,
  };
}

function renderCard(result: ReturnType<typeof output>) {
  render(
    <MemoryRouter>
      <DraftSpendingScheduleToolUIContent
        args={{
          name: "Rent",
          frequency: "monthly",
          startDate: "2026-09-01",
        }}
        argsText=""
        result={result}
        status={{ type: "complete" } as Props["status"]}
        toolName="draft_spending_schedule"
        toolCallId="tool-call-1"
        type="tool-call"
        addResult={vi.fn()}
        resume={vi.fn()}
      />
    </MemoryRouter>,
  );
}

describe("DraftSpendingScheduleToolUIContent", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocks.create.mockResolvedValue({ id: "schedule-1" });
    mocks.updateToolResult.mockResolvedValue(undefined);
  });

  it("does not create until the user confirms, then uses the existing schedule mutation", async () => {
    renderCard(output());

    expect(mocks.create).not.toHaveBeenCalled();
    expect(screen.getByText("1250.25 CAD")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Confirm and create" }));

    await waitFor(() => {
      expect(mocks.create).toHaveBeenCalledWith(
        expect.objectContaining({
          name: "Rent",
          template: expect.objectContaining({
            activities: [expect.objectContaining({ accountId: "cash-1", amount: "1250.25" })],
          }),
        }),
      );
      expect(mocks.updateToolResult).toHaveBeenCalledWith(
        expect.objectContaining({
          threadId: "thread-1",
          toolCallId: "tool-call-1",
          resultPatch: expect.objectContaining({
            submitted: true,
            createdScheduleId: "schedule-1",
          }),
        }),
      );
    });
  });

  it("blocks confirmation when account resolution is incomplete", () => {
    renderCard(output(false));

    expect(screen.getByRole("button", { name: "Confirm and create" })).toBeDisabled();
    expect(screen.getByText("activities[0].account")).toBeInTheDocument();
    expect(mocks.create).not.toHaveBeenCalled();
  });
});
