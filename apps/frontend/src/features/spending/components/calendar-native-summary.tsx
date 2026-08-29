import type { Account } from "@/lib/types";
import { cn } from "@/lib/utils";

import { summarizeNativeCashFlow } from "../lib/native-cash-flow";
import type { SpendingTransactionSummary } from "../types/cash-activity";
import type { SpendingUnit } from "../types/unit";
import { SpendingAmount } from "./spending-amount";

interface CalendarNativeSummaryProps {
  label: string;
  transactions: SpendingTransactionSummary[];
  accounts: Account[];
  unitsByCode: ReadonlyMap<string, SpendingUnit>;
  compact?: boolean;
}

export function CalendarNativeSummary({
  label,
  transactions,
  accounts,
  unitsByCode,
  compact = false,
}: CalendarNativeSummaryProps) {
  const summary = summarizeNativeCashFlow(
    transactions.flatMap((transaction) => transaction.activities),
    accounts,
  );

  if (summary.totals.length === 0) return null;

  return (
    <div className={cn("rounded-xl border", compact ? "p-3" : "p-4")}>
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <p className="text-muted-foreground text-[11px] font-medium uppercase tracking-wide">
            {label}
          </p>
          <p className="text-muted-foreground mt-1 text-[11px]">
            Native units · internal transfers excluded
          </p>
        </div>
        {(summary.missingFxCount > 0 || summary.conversionNeededCount > 0) && (
          <p
            className={cn(
              "rounded-full px-2 py-1 text-[10px]",
              summary.missingFxCount > 0
                ? "bg-amber-500/10 text-amber-700 dark:text-amber-400"
                : "bg-muted text-muted-foreground",
            )}
          >
            {summary.missingFxCount > 0
              ? `${summary.missingFxCount} missing account FX`
              : "Account FX covered"}
          </p>
        )}
      </div>
      <div
        className={cn("mt-3 grid gap-2", compact ? "grid-cols-1" : "sm:grid-cols-2 xl:grid-cols-3")}
      >
        {summary.totals.map((total) => (
          <div key={total.currency} className="bg-muted/35 rounded-lg px-3 py-2.5">
            <div className="flex items-center justify-between gap-3">
              <span className="text-xs font-semibold">{total.currency}</span>
              <span
                className={cn(
                  "text-sm font-semibold tabular-nums",
                  total.net < 0 ? "text-destructive" : "text-success",
                )}
              >
                {total.net > 0 ? "+" : total.net < 0 ? "−" : ""}
                <SpendingAmount
                  value={Math.abs(total.net)}
                  currency={total.currency}
                  unit={unitsByCode.get(total.currency)}
                />
              </span>
            </div>
            <div className="text-muted-foreground mt-1 flex items-center justify-between gap-3 text-[11px]">
              <span>
                In{" "}
                <SpendingAmount
                  value={total.inflow}
                  currency={total.currency}
                  unit={unitsByCode.get(total.currency)}
                />
              </span>
              <span>
                Out{" "}
                <SpendingAmount
                  value={total.outflow}
                  currency={total.currency}
                  unit={unitsByCode.get(total.currency)}
                />
              </span>
            </div>
          </div>
        ))}
      </div>
      {summary.totals.length > 1 && (
        <p className="text-muted-foreground mt-2 text-[10px]">
          Multiple units are intentionally not combined into one total.
        </p>
      )}
    </div>
  );
}
