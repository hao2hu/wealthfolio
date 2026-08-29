import { fireEvent, render, screen, waitFor } from "@/test/render";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";

import SpendingUnitsPage from "./spending-units-page";

const mocks = vi.hoisted(() => ({
  createUnit: vi.fn(),
  createValuation: vi.fn(),
}));

vi.mock("@/features/spending/hooks/use-spending-settings", () => ({
  useSpendingSettings: () => ({ isEnabled: true, isLoading: false }),
}));

vi.mock("@/features/spending/hooks/use-spending-units", () => ({
  useSpendingUnits: () => ({
    data: [
      {
        code: "CAD",
        name: "Canadian Dollar",
        kind: "fiat",
        decimalPlaces: 2,
        includeInNetWorth: true,
        needsReview: false,
        createdAt: "2026-08-01T00:00:00Z",
        updatedAt: "2026-08-01T00:00:00Z",
      },
    ],
    isLoading: false,
  }),
  useSpendingUnitValuations: () => ({ data: [], isLoading: false }),
  useSpendingUnitMutations: () => ({
    create: { isPending: false, mutateAsync: mocks.createUnit },
    createValuation: { isPending: false, mutateAsync: mocks.createValuation },
  }),
}));

if (typeof ResizeObserver === "undefined") {
  globalThis.ResizeObserver = class {
    observe() {
      return undefined;
    }
    unobserve() {
      return undefined;
    }
    disconnect() {
      return undefined;
    }
  } as typeof ResizeObserver;
}

function renderPage() {
  return render(
    <MemoryRouter>
      <SpendingUnitsPage />
    </MemoryRouter>,
  );
}

describe("SpendingUnitsPage portability", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocks.createUnit.mockResolvedValue({ code: "POINT" });
    mocks.createValuation.mockResolvedValue({ id: "valuation-point-cad" });
  });

  it("reviews a generic bundle before creating units and valuations", async () => {
    const { container } = renderPage();
    const file = new File(
      [
        JSON.stringify({
          version: 1,
          units: [
            {
              code: "CAD",
              name: "Canadian Dollar",
              kind: "fiat",
              decimalPlaces: 2,
              includeInNetWorth: true,
            },
            {
              code: "POINT",
              name: "Representative Points",
              symbol: "pt",
              kind: "reward",
              decimalPlaces: 4,
              valuationUnitCode: "CAD",
              includeInNetWorth: false,
            },
          ],
          valuations: [
            {
              id: "valuation-point-cad",
              fromUnitCode: "POINT",
              toUnitCode: "CAD",
              rate: "0.01234567",
              effectiveAt: "2026-08-01T00:00:00Z",
              source: "import",
              sourceRecordId: "source-valuation-1",
            },
          ],
        }),
      ],
      "unit-registry.json",
      { type: "application/json" },
    );
    const input = container.querySelector('input[type="file"]');
    expect(input).not.toBeNull();
    fireEvent.change(input!, { target: { files: [file] } });

    await screen.findByText("Review unit registry import");
    expect(screen.getByText("1 units to create")).toBeInTheDocument();
    expect(screen.getByText("1 units matched")).toBeInTheDocument();
    expect(screen.getByText("1 valuations to create")).toBeInTheDocument();
    expect(mocks.createUnit).not.toHaveBeenCalled();
    expect(mocks.createValuation).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Confirm import" }));
    await waitFor(() => {
      expect(mocks.createUnit).toHaveBeenCalledWith(
        expect.objectContaining({ code: "POINT", valuationUnitCode: "CAD" }),
      );
      expect(mocks.createValuation).toHaveBeenCalledWith(
        expect.objectContaining({ rate: "0.01234567", sourceRecordId: "source-valuation-1" }),
      );
    });
  });
});
