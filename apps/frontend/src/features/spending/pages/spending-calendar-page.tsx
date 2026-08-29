import { useAccounts } from "@/hooks/use-accounts";
import { useSettingsContext } from "@/lib/settings-provider";
import { cn } from "@/lib/utils";
import { Button, Icons, Page, PageContent, PageHeader, Skeleton } from "@wealthfolio/ui";
import { useMemo, useState } from "react";
import { Link } from "react-router-dom";

import { CalendarNativeSummary } from "../components/calendar-native-summary";
import { SpendingAmount, TransactionNativeAmounts } from "../components/spending-amount";
import { SpendingWorkspaceNav } from "../components/spending-workspace-nav";
import { useCashActivitySearch } from "../hooks/use-cash-activity-search";
import { useScheduleOccurrences, useSpendingSchedules } from "../hooks/use-spending-schedules";
import { useSpendingUnits } from "../hooks/use-spending-units";
import { getTransactionTextDisplay } from "../lib/transactions-helpers";
import {
  addCalendarDays,
  formatZonedDateKey,
  getZonedDateParts,
  localDateBoundaryToISOString,
  type ZonedCalendarDate,
} from "../lib/timezone";

const weekdayLabels = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

function dateKey({ year, month, day }: ZonedCalendarDate) {
  return `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

function datePartsFromKey(key: string): ZonedCalendarDate {
  const [year, month, day] = key.split("-").map(Number);
  return { year, month, day };
}

function dateForDisplay(key: string) {
  const { year, month, day } = datePartsFromKey(key);
  return new Date(year, month - 1, day, 12);
}

function monthBounds(month: Date, timezone?: string) {
  const first = new Date(month.getFullYear(), month.getMonth(), 1);
  const last = new Date(month.getFullYear(), month.getMonth() + 1, 0);
  return {
    startDate: localDateBoundaryToISOString(first, "start", timezone),
    endDate: localDateBoundaryToISOString(last, "end", timezone),
    firstDateKey: `${first.getFullYear()}-${String(first.getMonth() + 1).padStart(2, "0")}-01`,
    lastDateKey: `${last.getFullYear()}-${String(last.getMonth() + 1).padStart(2, "0")}-${String(last.getDate()).padStart(2, "0")}`,
  };
}

export default function SpendingCalendarPage() {
  const [month, setMonth] = useState(() => new Date());
  const [selectedDateKey, setSelectedDateKey] = useState<string | null>(null);
  const { settings } = useSettingsContext();
  const timezone = settings?.timezone?.trim() || undefined;
  const bounds = useMemo(() => monthBounds(month, timezone), [month, timezone]);
  const { transactions, transactionCount, isLoading } = useCashActivitySearch(
    {
      ...bounds,
      sortBy: "date",
      sortDir: "asc",
    },
    { pageSize: 250 },
  );
  const { data: schedules = [] } = useSpendingSchedules();
  const { accounts = [], isLoading: accountsLoading } = useAccounts({ filterActive: false });
  const { data: spendingUnits = [], isLoading: unitsLoading } = useSpendingUnits();
  const { data: occurrences = [], isLoading: occurrencesLoading } = useScheduleOccurrences(
    bounds.lastDateKey,
  );
  const monthOccurrences = useMemo(
    () =>
      occurrences.filter(
        (occurrence) =>
          occurrence.scheduledFor >= bounds.firstDateKey &&
          occurrence.scheduledFor <= bounds.lastDateKey,
      ),
    [bounds.firstDateKey, bounds.lastDateKey, occurrences],
  );
  const scheduleById = useMemo(
    () => new Map(schedules.map((schedule) => [schedule.id, schedule])),
    [schedules],
  );
  const accountById = useMemo(
    () => new Map(accounts.map((account) => [account.id, account])),
    [accounts],
  );
  const unitsByCode = useMemo(
    () => new Map(spendingUnits.map((unit) => [unit.code.toUpperCase(), unit])),
    [spendingUnits],
  );

  const transactionCountByDay = useMemo(() => {
    const counts = new Map<string, number>();
    transactions.forEach((transaction) => {
      const key = formatZonedDateKey(new Date(transaction.occurredAt), timezone);
      counts.set(key, (counts.get(key) ?? 0) + 1);
    });
    return counts;
  }, [timezone, transactions]);
  const occurrencesByDay = useMemo(() => {
    const grouped = new Map<string, typeof monthOccurrences>();
    monthOccurrences.forEach((occurrence) => {
      const items = grouped.get(occurrence.scheduledFor) ?? [];
      items.push(occurrence);
      grouped.set(occurrence.scheduledFor, items);
    });
    return grouped;
  }, [monthOccurrences]);

  const cells = useMemo(() => {
    const year = month.getFullYear();
    const monthIndex = month.getMonth();
    const firstWeekday = (new Date(year, monthIndex, 1).getDay() + 6) % 7;
    const daysInMonth = new Date(year, monthIndex + 1, 0).getDate();
    return [
      ...Array.from({ length: firstWeekday }, () => null),
      ...Array.from({ length: daysInMonth }, (_, index) => index + 1),
    ];
  }, [month]);

  const monthLabel = month.toLocaleDateString(undefined, { month: "long", year: "numeric" });
  const todayKey = formatZonedDateKey(new Date(), timezone);
  const effectiveSelectedDateKey =
    selectedDateKey &&
    selectedDateKey >= bounds.firstDateKey &&
    selectedDateKey <= bounds.lastDateKey
      ? selectedDateKey
      : todayKey >= bounds.firstDateKey && todayKey <= bounds.lastDateKey
        ? todayKey
        : bounds.firstDateKey;
  const selectedTransactions = transactions.filter(
    (transaction) =>
      formatZonedDateKey(new Date(transaction.occurredAt), timezone) === effectiveSelectedDateKey,
  );
  const selectedOccurrences = occurrencesByDay.get(effectiveSelectedDateKey) ?? [];
  const selectedDateLabel = dateForDisplay(effectiveSelectedDateKey).toLocaleDateString(undefined, {
    weekday: "long",
    month: "long",
    day: "numeric",
    year: "numeric",
  });

  function selectDate(nextKey: string) {
    const parts = datePartsFromKey(nextKey);
    if (parts.year !== month.getFullYear() || parts.month !== month.getMonth() + 1) {
      setMonth(new Date(parts.year, parts.month - 1, 1));
    }
    setSelectedDateKey(nextKey);
  }

  function moveSelectedDay(days: number) {
    selectDate(dateKey(addCalendarDays(datePartsFromKey(effectiveSelectedDateKey), days)));
  }

  function moveMonth(months: number) {
    const next = new Date(month.getFullYear(), month.getMonth() + months, 1);
    setMonth(next);
    setSelectedDateKey(dateKey({ year: next.getFullYear(), month: next.getMonth() + 1, day: 1 }));
  }

  function selectToday() {
    const today = getZonedDateParts(new Date(), timezone);
    setMonth(new Date(today.year, today.month - 1, 1));
    setSelectedDateKey(dateKey(today));
  }

  return (
    <Page>
      <PageHeader heading="Spending calendar" />
      <PageContent className="space-y-5">
        <SpendingWorkspaceNav />
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="font-serif text-xl font-medium">{monthLabel}</h2>
            <p className="text-muted-foreground mt-1 text-sm">
              {transactionCount} posted · {monthOccurrences.length} scheduled
            </p>
          </div>
          <div className="flex items-center gap-1">
            <Button
              variant="outline"
              size="icon"
              aria-label="Previous month"
              onClick={() => moveMonth(-1)}
            >
              <Icons.ChevronLeft className="size-4" />
            </Button>
            <Button variant="outline" size="sm" onClick={selectToday}>
              Today
            </Button>
            <Button
              variant="outline"
              size="icon"
              aria-label="Next month"
              onClick={() => moveMonth(1)}
            >
              <Icons.ChevronRight className="size-4" />
            </Button>
          </div>
        </div>

        <div className="text-muted-foreground flex flex-wrap items-center justify-between gap-2 text-xs">
          <div className="flex items-center gap-4">
            <span className="inline-flex items-center gap-1.5">
              <span className="bg-muted size-2 rounded-full" /> Posted transaction
            </span>
            <span className="inline-flex items-center gap-1.5">
              <span className="border-primary size-2 rounded-full border border-dashed" /> Scheduled
            </span>
          </div>
          <Link to="/settings/spending/schedules" className="hover:text-foreground hover:underline">
            Manage recurring schedules
          </Link>
        </div>

        {!isLoading && !accountsLoading && !unitsLoading && transactions.length > 0 && (
          <CalendarNativeSummary
            label={`${monthLabel} cash flow`}
            transactions={transactions}
            accounts={accounts}
            unitsByCode={unitsByCode}
          />
        )}

        {isLoading || occurrencesLoading || accountsLoading || unitsLoading ? (
          <Skeleton className="h-[34rem] rounded-xl" />
        ) : (
          <div className="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_23rem]">
            <div className="overflow-hidden rounded-xl border">
              <div className="grid grid-cols-7 border-b">
                {weekdayLabels.map((label) => (
                  <div
                    key={label}
                    className="text-muted-foreground px-2 py-2 text-center text-[11px] font-medium uppercase tracking-wide"
                  >
                    {label}
                  </div>
                ))}
              </div>
              <div className="grid grid-cols-7">
                {cells.map((day, index) => {
                  if (day === null) {
                    return (
                      <div
                        key={`empty-${index}`}
                        className="bg-muted/20 min-h-20 border-b border-r sm:min-h-24"
                      />
                    );
                  }
                  const key = dateKey({
                    year: month.getFullYear(),
                    month: month.getMonth() + 1,
                    day,
                  });
                  const count = transactionCountByDay.get(key) ?? 0;
                  const dayOccurrences = occurrencesByDay.get(key) ?? [];
                  const isToday = key === todayKey;
                  const isSelected = key === effectiveSelectedDateKey;
                  return (
                    <button
                      type="button"
                      key={key}
                      onClick={() => selectDate(key)}
                      aria-label={`${key}: ${count} posted, ${dayOccurrences.length} scheduled`}
                      aria-pressed={isSelected}
                      className={cn(
                        "hover:bg-muted/40 min-h-20 border-b border-r p-1.5 text-left transition-colors sm:min-h-24 sm:p-2",
                        (count > 0 || dayOccurrences.length > 0) && "bg-primary/[0.025]",
                        isSelected && "ring-primary bg-primary/[0.06] ring-2 ring-inset",
                      )}
                    >
                      <span
                        className={cn(
                          "inline-flex size-7 items-center justify-center rounded-full text-xs",
                          isToday && "bg-primary text-primary-foreground",
                          isSelected && !isToday && "bg-muted font-semibold",
                        )}
                      >
                        {day}
                      </span>
                      {count > 0 && (
                        <div className="bg-muted mt-2 truncate rounded-md px-1.5 py-1 text-[10px] sm:px-2 sm:text-xs">
                          <span className="sm:hidden">{count} tx</span>
                          <span className="hidden sm:inline">
                            {count} transaction{count === 1 ? "" : "s"}
                          </span>
                        </div>
                      )}
                      {dayOccurrences.length > 0 && (
                        <div className="border-primary/50 text-primary mt-1 truncate rounded-md border border-dashed px-1.5 py-1 text-[10px]">
                          {dayOccurrences.length} due
                        </div>
                      )}
                    </button>
                  );
                })}
              </div>
            </div>

            <aside className="bg-card overflow-hidden rounded-xl border xl:sticky xl:top-4">
              <div className="border-b p-4">
                <div className="flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <p className="text-muted-foreground text-xs font-medium uppercase tracking-wide">
                      Selected day
                    </p>
                    <h3 className="mt-1 font-serif text-lg font-medium">{selectedDateLabel}</h3>
                  </div>
                  <div className="flex shrink-0 items-center gap-1">
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label="Previous day"
                      onClick={() => moveSelectedDay(-1)}
                    >
                      <Icons.ChevronLeft className="size-4" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label="Next day"
                      onClick={() => moveSelectedDay(1)}
                    >
                      <Icons.ChevronRight className="size-4" />
                    </Button>
                  </div>
                </div>
                <div className="text-muted-foreground mt-2 text-xs">
                  {selectedTransactions.length} posted · {selectedOccurrences.length} scheduled
                </div>
              </div>

              <div className="max-h-[35rem] space-y-5 overflow-y-auto p-4">
                <CalendarNativeSummary
                  label="Day cash flow"
                  transactions={selectedTransactions}
                  accounts={accounts}
                  unitsByCode={unitsByCode}
                  compact
                />
                <section>
                  <div className="mb-2 flex items-center justify-between gap-3">
                    <h4 className="text-sm font-medium">Posted transactions</h4>
                    {selectedTransactions.length > 0 && (
                      <Link
                        to={`/spending/transactions?from=${effectiveSelectedDateKey}&to=${effectiveSelectedDateKey}`}
                        className="text-muted-foreground hover:text-foreground text-xs hover:underline"
                      >
                        View all
                      </Link>
                    )}
                  </div>
                  {selectedTransactions.length === 0 ? (
                    <p className="text-muted-foreground rounded-lg border border-dashed px-3 py-5 text-center text-xs">
                      No posted transactions.
                    </p>
                  ) : (
                    <div className="space-y-2">
                      {selectedTransactions.map((transaction) => {
                        const text = getTransactionTextDisplay(transaction);
                        const accountNames = [
                          ...new Set(
                            transaction.activities.map(
                              (activity) =>
                                accountById.get(activity.accountId)?.name ?? activity.accountId,
                            ),
                          ),
                        ].join(" ↔ ");
                        return (
                          <Link
                            key={transaction.id}
                            to={`/spending/transactions?from=${effectiveSelectedDateKey}&to=${effectiveSelectedDateKey}&q=${encodeURIComponent(text.merchant ?? text.name ?? text.notes ?? "")}`}
                            className="hover:bg-muted/50 flex items-start gap-3 rounded-lg border p-3 transition-colors"
                          >
                            <div className="bg-muted mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-full">
                              <Icons.ReceiptText className="text-muted-foreground size-4" />
                            </div>
                            <div className="min-w-0 flex-1">
                              <p className="truncate text-sm font-medium">
                                {text.merchant ?? text.name ?? text.notes ?? "Untitled transaction"}
                              </p>
                              {text.name && text.name !== text.merchant && (
                                <p className="text-muted-foreground truncate text-xs">
                                  {text.name}
                                </p>
                              )}
                              <p className="text-muted-foreground mt-1 truncate text-[11px]">
                                {accountNames}
                              </p>
                            </div>
                            <TransactionNativeAmounts
                              activities={transaction.activities}
                              accounts={accounts}
                              unitsByCode={unitsByCode}
                              className="shrink-0 text-xs font-medium tabular-nums"
                            />
                          </Link>
                        );
                      })}
                    </div>
                  )}
                </section>

                <section>
                  <div className="mb-2 flex items-center justify-between gap-3">
                    <h4 className="text-sm font-medium">Scheduled</h4>
                    <Link
                      to="/settings/spending/schedules"
                      className="text-muted-foreground hover:text-foreground text-xs hover:underline"
                    >
                      Manage
                    </Link>
                  </div>
                  {selectedOccurrences.length === 0 ? (
                    <p className="text-muted-foreground rounded-lg border border-dashed px-3 py-5 text-center text-xs">
                      Nothing scheduled.
                    </p>
                  ) : (
                    <div className="space-y-2">
                      {selectedOccurrences.map((occurrence) => {
                        const schedule = scheduleById.get(occurrence.scheduleId);
                        return (
                          <div
                            key={occurrence.id}
                            className="border-primary/30 bg-primary/[0.025] flex items-start gap-3 rounded-lg border border-dashed p-3"
                          >
                            <div className="bg-primary/10 mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-full">
                              <Icons.Calendar className="text-primary size-4" />
                            </div>
                            <div className="min-w-0 flex-1">
                              <p className="truncate text-sm font-medium">
                                {schedule?.name ?? "Recurring transaction"}
                              </p>
                              <p className="text-muted-foreground mt-0.5 text-xs capitalize">
                                {occurrence.status}
                                {schedule ? ` · ${schedule.frequency}` : ""}
                              </p>
                              {schedule?.template.activities.map((activity, index) => (
                                <div
                                  key={`${occurrence.id}-${index}`}
                                  className="text-muted-foreground mt-1 flex items-center justify-between gap-2 text-[11px]"
                                >
                                  <span className="truncate">
                                    {accountById.get(activity.accountId)?.name ??
                                      activity.accountId}
                                  </span>
                                  <SpendingAmount
                                    value={Math.abs(Number(activity.amount) || 0)}
                                    currency={activity.currency}
                                    unit={unitsByCode.get(activity.currency.toUpperCase())}
                                    className="text-foreground shrink-0 tabular-nums"
                                  />
                                </div>
                              ))}
                            </div>
                          </div>
                        );
                      })}
                    </div>
                  )}
                </section>
              </div>
            </aside>
          </div>
        )}
      </PageContent>
    </Page>
  );
}
