import { useAccounts } from "@/hooks/use-accounts";
import { Button, Icons, Skeleton } from "@wealthfolio/ui";
import { useMemo } from "react";
import { Link } from "react-router-dom";

import { useSettingsContext } from "@/lib/settings-provider";

import { useScheduleOccurrences, useSpendingSchedules } from "../hooks/use-spending-schedules";
import { useSpendingUnits } from "../hooks/use-spending-units";
import { addCalendarDays, getZonedDateParts, type ZonedCalendarDate } from "../lib/timezone";
import { SpendingAmount } from "./spending-amount";

function dateKey({ year, month, day }: ZonedCalendarDate) {
  return `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

function daysBetween(start: ZonedCalendarDate, endKey: string) {
  const [year, month, day] = endKey.split("-").map(Number);
  return Math.round(
    (Date.UTC(year, month - 1, day) - Date.UTC(start.year, start.month - 1, start.day)) /
      86_400_000,
  );
}

function relativeDayLabel(days: number) {
  if (days === 0) return "Today";
  if (days === 1) return "Tomorrow";
  return `In ${days} days`;
}

export function UpcomingRecurringPanel() {
  const { settings } = useSettingsContext();
  const timezone = settings?.timezone?.trim() || undefined;
  const today = getZonedDateParts(new Date(), timezone);
  const todayKey = dateKey(today);
  const throughKey = dateKey(addCalendarDays(today, 90));
  const { data: schedules = [], isLoading: schedulesLoading } = useSpendingSchedules();
  const { data: occurrences = [], isLoading: occurrencesLoading } =
    useScheduleOccurrences(throughKey);
  const { accounts = [], isLoading: accountsLoading } = useAccounts({ filterActive: false });
  const { data: units = [], isLoading: unitsLoading } = useSpendingUnits();
  const scheduleById = useMemo(
    () => new Map(schedules.map((schedule) => [schedule.id, schedule])),
    [schedules],
  );
  const accountById = useMemo(
    () => new Map(accounts.map((account) => [account.id, account])),
    [accounts],
  );
  const unitsByCode = useMemo(
    () => new Map(units.map((unit) => [unit.code.toUpperCase(), unit])),
    [units],
  );
  const upcoming = useMemo(
    () =>
      occurrences
        .filter((occurrence) => {
          const schedule = scheduleById.get(occurrence.scheduleId);
          return (
            occurrence.status === "upcoming" &&
            occurrence.scheduledFor >= todayKey &&
            occurrence.scheduledFor <= throughKey &&
            schedule?.status === "active"
          );
        })
        .sort((a, b) => a.scheduledFor.localeCompare(b.scheduledFor)),
    [occurrences, scheduleById, throughKey, todayKey],
  );
  const isLoading = schedulesLoading || occurrencesLoading || accountsLoading || unitsLoading;

  return (
    <section className="border-border/50 bg-card/60 rounded-xl border p-4 backdrop-blur-xl md:p-5">
      <div className="flex items-start justify-between gap-4">
        <div>
          <p className="text-muted-foreground text-[11px] font-semibold uppercase tracking-[0.12em]">
            Coming up
          </p>
          <h2 className="mt-1 font-serif text-lg font-medium">Recurring transactions</h2>
          <p className="text-muted-foreground mt-1 text-xs">
            Expected records stay separate from posted spending and balances.
          </p>
        </div>
        <Button size="sm" variant="outline" asChild>
          <Link to="/spending/calendar">Open calendar</Link>
        </Button>
      </div>

      {isLoading ? (
        <div className="mt-4 grid gap-2 md:grid-cols-2 xl:grid-cols-3">
          {Array.from({ length: 3 }).map((_, index) => (
            <Skeleton key={index} className="h-20 rounded-lg" />
          ))}
        </div>
      ) : upcoming.length === 0 ? (
        <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-dashed px-4 py-4">
          <p className="text-muted-foreground text-sm">Nothing expected in the next 90 days.</p>
          <Link
            to="/settings/spending/schedules"
            className="text-sm font-medium underline-offset-4 hover:underline"
          >
            Manage schedules
          </Link>
        </div>
      ) : (
        <>
          <div className="mt-4 grid gap-2 md:grid-cols-2 xl:grid-cols-3">
            {upcoming.slice(0, 6).map((occurrence) => {
              const schedule = scheduleById.get(occurrence.scheduleId);
              if (!schedule) return null;
              const days = daysBetween(today, occurrence.scheduledFor);
              return (
                <Link
                  key={occurrence.id}
                  to="/spending/calendar"
                  className="hover:bg-muted/45 group flex items-start gap-3 rounded-lg border p-3 transition-colors"
                >
                  <span className="bg-primary/10 flex size-9 shrink-0 items-center justify-center rounded-full">
                    <Icons.Calendar className="text-primary size-4" />
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm font-medium">{schedule.name}</span>
                    <span className="text-muted-foreground mt-0.5 block text-[11px]">
                      {relativeDayLabel(days)} · {occurrence.scheduledFor}
                    </span>
                    <span className="text-muted-foreground mt-1 block truncate text-[11px] capitalize">
                      {schedule.frequency}
                      {schedule.template.activities[0]
                        ? ` · ${accountById.get(schedule.template.activities[0].accountId)?.name ?? schedule.template.activities[0].accountId}`
                        : ""}
                    </span>
                  </span>
                  <span className="flex shrink-0 flex-col items-end text-xs font-medium tabular-nums">
                    {schedule.template.activities.slice(0, 2).map((activity, index) => (
                      <SpendingAmount
                        key={`${occurrence.id}-${index}`}
                        value={Math.abs(Number(activity.amount) || 0)}
                        currency={activity.currency}
                        unit={unitsByCode.get(activity.currency.toUpperCase())}
                      />
                    ))}
                  </span>
                </Link>
              );
            })}
          </div>
          <div className="mt-3 flex items-center justify-between gap-3">
            <p className="text-muted-foreground text-xs">
              {upcoming.length} upcoming in the next 90 days
            </p>
            <Link
              to="/settings/spending/schedules"
              className="text-muted-foreground hover:text-foreground text-xs underline-offset-4 hover:underline"
            >
              Manage schedules
            </Link>
          </div>
        </>
      )}
    </section>
  );
}
