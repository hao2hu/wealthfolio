import { useMemo } from "react";

import { useSpendingUnits } from "@/features/spending/hooks/use-spending-units";

import { OverviewCard, type OverviewChip } from "./overview-card";

export function UnitsOverviewCard() {
  const { data: units = [], isLoading, isError } = useSpendingUnits();
  const customUnits = units.filter((unit) => unit.kind !== "fiat" || unit.needsReview);
  const chips = useMemo<OverviewChip[]>(
    () =>
      customUnits.map((unit) => ({
        id: unit.code,
        name: `${unit.symbol ?? unit.code} · ${unit.name}`,
        color: unit.needsReview ? "#f59e0b" : null,
      })),
    [customUnits],
  );

  return (
    <OverviewCard
      title="Units and valuations"
      description={`${units.length} registered · ${customUnits.length} custom or review-required`}
      chips={chips}
      manageHref="/settings/spending/units"
      emptyTitle="No custom units"
      emptyDescription="Add rewards, credits, or another non-fiat spending unit."
      emptyCtaLabel="Manage units"
      isLoading={isLoading}
      isError={isError}
      errorTitle="Units unavailable"
      errorDescription="Registered spending units could not be loaded."
      chipShape="tag"
      maxVisible={12}
    />
  );
}
