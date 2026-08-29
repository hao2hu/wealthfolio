import type { Account } from "@/lib/types";

import { getTransactionDisplay } from "./transactions-helpers";
import type { CashActivity } from "../types/cash-activity";

export interface NativeCashFlowTotal {
  currency: string;
  inflow: number;
  outflow: number;
  net: number;
  activityCount: number;
}

export interface NativeCashFlowSummary {
  totals: NativeCashFlowTotal[];
  conversionNeededCount: number;
  missingFxCount: number;
}

export function summarizeNativeCashFlow(
  activities: CashActivity[],
  accounts: Account[],
): NativeCashFlowSummary {
  const accountById = new Map(accounts.map((account) => [account.id, account]));
  const totalsByCurrency = new Map<string, NativeCashFlowTotal>();
  let conversionNeededCount = 0;
  let missingFxCount = 0;

  activities.forEach((activity) => {
    const account = accountById.get(activity.accountId);
    const currency = activity.currency.toUpperCase();
    const total = totalsByCurrency.get(currency) ?? {
      currency,
      inflow: 0,
      outflow: 0,
      net: 0,
      activityCount: 0,
    };
    const display = getTransactionDisplay(activity, account?.accountType);
    const amount = Math.abs(display.safeAmount);

    if (display.isOutflow || display.isSaving) total.outflow += amount;
    if (display.isIncome || display.isRefund) total.inflow += amount;
    total.net = total.inflow - total.outflow;
    total.activityCount += 1;
    totalsByCurrency.set(currency, total);

    if (account && account.currency.toUpperCase() !== currency) {
      conversionNeededCount += 1;
      if (!activity.fxRate || Number(activity.fxRate) <= 0) missingFxCount += 1;
    }
  });

  return {
    totals: [...totalsByCurrency.values()].sort((a, b) => a.currency.localeCompare(b.currency)),
    conversionNeededCount,
    missingFxCount,
  };
}
