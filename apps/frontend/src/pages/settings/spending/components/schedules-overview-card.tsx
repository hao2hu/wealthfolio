import { useMemo } from "react";

import { useSpendingSchedules } from "@/features/spending/hooks/use-spending-schedules";

import { OverviewCard, type OverviewChip } from "./overview-card";

export function SchedulesOverviewCard() {
  const { data: schedules = [], isLoading, isError } = useSpendingSchedules();
  const chips = useMemo<OverviewChip[]>(
    () =>
      schedules.map((schedule) => ({
        id: schedule.id,
        name: schedule.name,
        color: schedule.status === "active" ? "#22c55e" : null,
      })),
    [schedules],
  );

  return (
    <OverviewCard
      title="Recurring schedules"
      description={`${schedules.filter((item) => item.status === "active").length} active schedule(s)`}
      chips={chips}
      manageHref="/settings/spending/schedules"
      emptyTitle="No recurring schedules"
      emptyDescription="Track rent, subscriptions, income, transfers, and other repeating records."
      emptyCtaLabel="Create schedule"
      isLoading={isLoading}
      isError={isError}
      errorTitle="Schedules unavailable"
      errorDescription="Recurring schedules could not be loaded."
      chipShape="tag"
      maxVisible={12}
    />
  );
}
