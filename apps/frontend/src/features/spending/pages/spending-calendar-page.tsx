import { useSettingsContext } from "@/lib/settings-provider";
import { cn } from "@/lib/utils";
import { Button, Icons, Page, PageContent, PageHeader, Skeleton } from "@wealthfolio/ui";
import { useMemo, useState } from "react";

import { SpendingWorkspaceNav } from "../components/spending-workspace-nav";
import { useCashActivitySearch } from "../hooks/use-cash-activity-search";
import { formatZonedDateKey, localDateBoundaryToISOString } from "../lib/timezone";

const weekdayLabels = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

function monthBounds(month: Date, timezone?: string) {
  const first = new Date(month.getFullYear(), month.getMonth(), 1);
  const last = new Date(month.getFullYear(), month.getMonth() + 1, 0);
  return {
    startDate: localDateBoundaryToISOString(first, "start", timezone),
    endDate: localDateBoundaryToISOString(last, "end", timezone),
  };
}

export default function SpendingCalendarPage() {
  const [month, setMonth] = useState(() => new Date());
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

  const transactionCountByDay = useMemo(() => {
    const counts = new Map<string, number>();
    transactions.forEach((transaction) => {
      const key = formatZonedDateKey(new Date(transaction.occurredAt), timezone);
      counts.set(key, (counts.get(key) ?? 0) + 1);
    });
    return counts;
  }, [timezone, transactions]);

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

  return (
    <Page>
      <PageHeader heading="Spending calendar" />
      <PageContent className="space-y-5">
        <SpendingWorkspaceNav />
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="font-serif text-xl font-medium">{monthLabel}</h2>
            <p className="text-muted-foreground mt-1 text-sm">
              {transactionCount} transaction{transactionCount === 1 ? "" : "s"} this month
            </p>
          </div>
          <div className="flex items-center gap-1">
            <Button
              variant="outline"
              size="icon"
              aria-label="Previous month"
              onClick={() =>
                setMonth((current) => new Date(current.getFullYear(), current.getMonth() - 1, 1))
              }
            >
              <Icons.ChevronLeft className="size-4" />
            </Button>
            <Button variant="outline" size="sm" onClick={() => setMonth(new Date())}>
              Today
            </Button>
            <Button
              variant="outline"
              size="icon"
              aria-label="Next month"
              onClick={() =>
                setMonth((current) => new Date(current.getFullYear(), current.getMonth() + 1, 1))
              }
            >
              <Icons.ChevronRight className="size-4" />
            </Button>
          </div>
        </div>

        {isLoading ? (
          <Skeleton className="h-[34rem] rounded-xl" />
        ) : (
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
                      className="bg-muted/20 min-h-24 border-b border-r"
                    />
                  );
                }
                const date = new Date(month.getFullYear(), month.getMonth(), day);
                const key = formatZonedDateKey(date, timezone);
                const count = transactionCountByDay.get(key) ?? 0;
                const isToday = key === formatZonedDateKey(new Date(), timezone);
                return (
                  <div
                    key={key}
                    className={cn(
                      "min-h-24 border-b border-r p-2",
                      count > 0 && "bg-primary/[0.025]",
                    )}
                  >
                    <span
                      className={cn(
                        "inline-flex size-7 items-center justify-center rounded-full text-xs",
                        isToday && "bg-primary text-primary-foreground",
                      )}
                    >
                      {day}
                    </span>
                    {count > 0 && (
                      <div className="bg-muted mt-2 rounded-md px-2 py-1 text-xs">
                        <span className="sm:hidden">{count} tx</span>
                        <span className="hidden sm:inline">
                          {count} transaction{count === 1 ? "" : "s"}
                        </span>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>
        )}
      </PageContent>
    </Page>
  );
}
