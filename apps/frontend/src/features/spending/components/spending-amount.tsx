import type { HTMLAttributes } from "react";

import type { Account } from "@/lib/types";
import { cn } from "@/lib/utils";
import { PrivacyAmount, useBalancePrivacy, useNumberFormatting } from "@wealthfolio/ui";

import { getTransactionDisplay } from "../lib/transactions-helpers";
import type { CashActivity } from "../types/cash-activity";
import type { SpendingUnit } from "../types/unit";

interface SpendingAmountProps extends HTMLAttributes<HTMLSpanElement> {
  value: number;
  currency: string;
  unit?: SpendingUnit;
}

export function SpendingAmount({
  value,
  currency,
  unit,
  className,
  ...props
}: SpendingAmountProps) {
  const { isBalanceHidden } = useBalancePrivacy();
  const { formatDecimal } = useNumberFormatting();

  if (!unit || unit.kind === "fiat") {
    return <PrivacyAmount value={value} currency={currency} className={className} {...props} />;
  }

  const precision = Math.max(0, Math.min(12, unit.decimalPlaces));
  const formatted = formatDecimal(value, {
    minimumFractionDigits: precision,
    maximumFractionDigits: precision,
  });
  const unitLabel = unit.symbol?.trim() || unit.code;

  return (
    <span className={cn(className)} title={`${unit.name} (${unit.code})`} {...props}>
      {isBalanceHidden ? "••••" : `${formatted} ${unitLabel}`}
    </span>
  );
}

interface TransactionNativeAmountsProps {
  activities: CashActivity[];
  accounts: Account[];
  unitsByCode: ReadonlyMap<string, SpendingUnit>;
  className?: string;
}

export function TransactionNativeAmounts({
  activities,
  accounts,
  unitsByCode,
  className,
}: TransactionNativeAmountsProps) {
  const accountById = new Map(accounts.map((account) => [account.id, account]));
  const hasMixedUnits =
    new Set(activities.map((activity) => activity.currency.toUpperCase())).size > 1;
  const displayed = hasMixedUnits ? activities : activities.slice(0, 1);

  return (
    <span className={cn("inline-flex flex-col items-end", className)}>
      {displayed.map((activity) => {
        const account = accountById.get(activity.accountId);
        const { isOutflow, isSaving, isNeutral, sign, safeAmount } = getTransactionDisplay(
          activity,
          account?.accountType,
        );
        return (
          <span
            key={activity.id}
            className={cn(
              "whitespace-nowrap",
              isSaving
                ? "text-[#6B8E54]"
                : isOutflow
                  ? "text-destructive"
                  : isNeutral
                    ? "text-muted-foreground"
                    : "text-success",
            )}
          >
            {sign}
            <SpendingAmount
              value={Math.abs(safeAmount)}
              currency={activity.currency}
              unit={unitsByCode.get(activity.currency.toUpperCase())}
            />
          </span>
        );
      })}
    </span>
  );
}
