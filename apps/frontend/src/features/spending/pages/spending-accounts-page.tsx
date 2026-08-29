import { useAccounts } from "@/hooks/use-accounts";
import { useCurrentAccountValuations } from "@/hooks/use-current-account-valuations";
import {
  AccountPurpose,
  defaultGroupForAccountType,
  isLiabilityAccountType,
} from "@/lib/constants";
import { useSettingsContext } from "@/lib/settings-provider";
import { cn } from "@/lib/utils";
import {
  Badge,
  Button,
  EmptyPlaceholder,
  Icons,
  Page,
  PageContent,
  PageHeader,
  Skeleton,
} from "@wealthfolio/ui";
import { useMemo, useState } from "react";
import { Link } from "react-router-dom";

import { CalendarNativeSummary } from "../components/calendar-native-summary";
import { SpendingAmount, TransactionNativeAmounts } from "../components/spending-amount";
import { SpendingWorkspaceNav } from "../components/spending-workspace-nav";
import { useCashActivitySearch } from "../hooks/use-cash-activity-search";
import { useSpendingSettings } from "../hooks/use-spending-settings";
import { useSpendingUnits } from "../hooks/use-spending-units";
import { getTransactionTextDisplay } from "../lib/transactions-helpers";
import {
  daysInCalendarMonth,
  getZonedDateParts,
  zonedCalendarDateBoundaryToDate,
} from "../lib/timezone";

const MISSING_FX_WARNING = "Some exchange rates are missing, so this value may be approximate.";

function currentMonthBounds(timezone?: string) {
  const today = getZonedDateParts(new Date(), timezone);
  const first = { ...today, day: 1 };
  const last = { ...today, day: daysInCalendarMonth(today.year, today.month) };
  return {
    startDate: zonedCalendarDateBoundaryToDate(first, "start", timezone).toISOString(),
    endDate: zonedCalendarDateBoundaryToDate(last, "end", timezone).toISOString(),
    firstDateKey: `${today.year}-${String(today.month).padStart(2, "0")}-01`,
    lastDateKey: `${today.year}-${String(today.month).padStart(2, "0")}-${String(last.day).padStart(2, "0")}`,
    label: new Date(today.year, today.month - 1, 1).toLocaleDateString(undefined, {
      month: "long",
      year: "numeric",
    }),
  };
}

export default function SpendingAccountsPage() {
  const [selectedAccountId, setSelectedAccountId] = useState<string | null>(null);
  const { accountIds } = useSpendingSettings();
  const { settings } = useSettingsContext();
  const timezone = settings?.timezone?.trim() || undefined;
  const { accounts, isLoading } = useAccounts({
    filterActive: false,
    includeArchived: true,
    accountPurpose: AccountPurpose.SPENDING,
  });
  const selectedAccounts = useMemo(
    () => accounts.filter((account) => accountIds.includes(account.id)),
    [accountIds, accounts],
  );
  const effectiveSelectedAccount =
    selectedAccounts.find((account) => account.id === selectedAccountId) ?? selectedAccounts[0];
  const groups = useMemo(() => {
    const grouped = new Map<string, typeof selectedAccounts>();
    selectedAccounts.forEach((account) => {
      const group = account.group?.trim() || defaultGroupForAccountType(account.accountType);
      grouped.set(group, [...(grouped.get(group) ?? []), account]);
    });
    const preferredOrder = ["Cash", "Points", "Life / Giftcard", "Credit"];
    return [...grouped.entries()].sort(([left], [right]) => {
      const leftIndex = preferredOrder.indexOf(left);
      const rightIndex = preferredOrder.indexOf(right);
      if (leftIndex !== -1 || rightIndex !== -1) {
        return (
          (leftIndex === -1 ? preferredOrder.length : leftIndex) -
          (rightIndex === -1 ? preferredOrder.length : rightIndex)
        );
      }
      return left.localeCompare(right);
    });
  }, [selectedAccounts]);
  const accountIdsForValuation = useMemo(
    () => selectedAccounts.map((account) => account.id),
    [selectedAccounts],
  );
  const { currentAccountValuations = [], isLoading: valuationsLoading } =
    useCurrentAccountValuations(accountIdsForValuation);
  const valuationByAccountId = useMemo(
    () => new Map(currentAccountValuations.map((valuation) => [valuation.accountId, valuation])),
    [currentAccountValuations],
  );
  const bounds = useMemo(() => currentMonthBounds(timezone), [timezone]);
  const {
    transactions,
    transactionCount,
    isLoading: transactionsLoading,
  } = useCashActivitySearch(
    {
      accountIds: effectiveSelectedAccount ? [effectiveSelectedAccount.id] : undefined,
      startDate: bounds.startDate,
      endDate: bounds.endDate,
      sortBy: "date",
      sortDir: "desc",
    },
    { pageSize: 100, enabled: !!effectiveSelectedAccount },
  );
  const { data: spendingUnits = [], isLoading: unitsLoading } = useSpendingUnits();
  const unitsByCode = useMemo(
    () => new Map(spendingUnits.map((unit) => [unit.code.toUpperCase(), unit])),
    [spendingUnits],
  );

  const selectedValuation = effectiveSelectedAccount
    ? valuationByAccountId.get(effectiveSelectedAccount.id)
    : undefined;
  const selectedUnit = effectiveSelectedAccount
    ? unitsByCode.get(effectiveSelectedAccount.currency.toUpperCase())
    : undefined;
  const usesNativeOnlyRewardValue =
    selectedUnit?.kind === "reward" &&
    !selectedUnit.includeInNetWorth &&
    selectedValuation?.fxRateToBase == null;
  const selectedValuationWarnings =
    selectedValuation?.warnings.filter(
      (warning) => !(usesNativeOnlyRewardValue && warning === MISSING_FX_WARNING),
    ) ?? [];
  const isCreditCard = isLiabilityAccountType(effectiveSelectedAccount?.accountType);
  const selectedBalance = Math.abs(
    selectedValuation?.totalValue ?? effectiveSelectedAccount?.balance ?? 0,
  );
  const latestTransactions = transactions.slice(0, 6);
  const needsReviewCount = transactions.filter(
    (transaction) => transaction.reviewState === "needs_review",
  ).length;

  return (
    <Page>
      <PageHeader heading="Spending accounts" />
      <PageContent className="space-y-5">
        <SpendingWorkspaceNav />
        <div>
          <h2 className="font-serif text-xl font-medium">Accounts in this workspace</h2>
          <p className="text-muted-foreground mt-1 text-sm">
            Cash, points, stored value, and credit stay organized without losing their accounting
            semantics.
          </p>
        </div>

        {isLoading || valuationsLoading ? (
          <div className="grid gap-4 lg:grid-cols-[19rem_minmax(0,1fr)]">
            <Skeleton className="h-[34rem] rounded-xl" />
            <Skeleton className="h-[34rem] rounded-xl" />
          </div>
        ) : selectedAccounts.length === 0 ? (
          <EmptyPlaceholder>
            <EmptyPlaceholder.Icon name="Wallet" />
            <EmptyPlaceholder.Title>No spending accounts selected</EmptyPlaceholder.Title>
            <EmptyPlaceholder.Description>
              Choose cash and credit-card accounts in Spending settings.
            </EmptyPlaceholder.Description>
          </EmptyPlaceholder>
        ) : (
          <div className="grid items-start gap-4 lg:grid-cols-[19rem_minmax(0,1fr)]">
            <aside className="bg-card overflow-hidden rounded-xl border lg:sticky lg:top-4">
              <div className="border-b p-4">
                <p className="text-sm font-medium">{selectedAccounts.length} accounts</p>
                <p className="text-muted-foreground mt-1 text-xs">Grouped by account group</p>
              </div>
              <div className="max-h-[18rem] overflow-y-auto p-2 lg:max-h-[40rem]">
                {groups.map(([group, groupAccounts]) => (
                  <section key={group} className="mb-3 last:mb-0">
                    <h3 className="text-muted-foreground px-2 py-1.5 text-[10px] font-medium uppercase tracking-wide">
                      {group}
                    </h3>
                    <div className="space-y-1">
                      {groupAccounts.map((account) => {
                        const valuation = valuationByAccountId.get(account.id);
                        const active = account.id === effectiveSelectedAccount?.id;
                        const Icon = isLiabilityAccountType(account.accountType)
                          ? Icons.CreditCard
                          : Icons.Wallet;
                        return (
                          <button
                            key={account.id}
                            type="button"
                            onClick={() => setSelectedAccountId(account.id)}
                            aria-pressed={active}
                            className={cn(
                              "hover:bg-muted/60 flex w-full items-center gap-3 rounded-lg px-2.5 py-2.5 text-left transition-colors",
                              active && "bg-muted",
                            )}
                          >
                            <span className="bg-background flex size-8 shrink-0 items-center justify-center rounded-full border">
                              <Icon className="text-muted-foreground size-4" />
                            </span>
                            <span className="min-w-0 flex-1">
                              <span className="block truncate text-sm font-medium">
                                {account.name}
                              </span>
                              <span className="text-muted-foreground block truncate text-[11px]">
                                {account.currency}
                                {account.isArchived ? " · Archived" : ""}
                              </span>
                            </span>
                            <SpendingAmount
                              value={Math.abs(valuation?.totalValue ?? account.balance ?? 0)}
                              currency={account.currency}
                              unit={unitsByCode.get(account.currency.toUpperCase())}
                              className="shrink-0 text-xs font-medium tabular-nums"
                            />
                          </button>
                        );
                      })}
                    </div>
                  </section>
                ))}
              </div>
            </aside>

            {effectiveSelectedAccount && (
              <div className="space-y-4">
                <section className="bg-card rounded-xl border p-5">
                  <div className="flex flex-wrap items-start justify-between gap-4">
                    <div className="flex min-w-0 items-start gap-3">
                      <div className="bg-muted flex size-11 shrink-0 items-center justify-center rounded-full">
                        {isCreditCard ? (
                          <Icons.CreditCard className="size-5" />
                        ) : (
                          <Icons.Wallet className="size-5" />
                        )}
                      </div>
                      <div className="min-w-0">
                        <div className="flex flex-wrap items-center gap-2">
                          <h3 className="truncate font-serif text-xl font-medium">
                            {effectiveSelectedAccount.name}
                          </h3>
                          <Badge
                            variant={effectiveSelectedAccount.isArchived ? "outline" : "secondary"}
                          >
                            {effectiveSelectedAccount.isArchived ? "Archived" : "Active"}
                          </Badge>
                        </div>
                        <p className="text-muted-foreground mt-1 text-xs">
                          {isCreditCard ? "Credit card" : "Cash account"} ·{" "}
                          {effectiveSelectedAccount.currency}
                          {effectiveSelectedAccount.group
                            ? ` · ${effectiveSelectedAccount.group}`
                            : ""}
                        </p>
                      </div>
                    </div>
                    <div className="flex flex-wrap gap-2">
                      <Button size="sm" asChild>
                        <Link
                          to={`/spending/transactions?accounts=${encodeURIComponent(effectiveSelectedAccount.id)}`}
                        >
                          Transactions
                        </Link>
                      </Button>
                      <Button size="sm" variant="outline" asChild>
                        <Link to={`/accounts/${effectiveSelectedAccount.id}`}>Account details</Link>
                      </Button>
                    </div>
                  </div>

                  <div className="mt-5 grid gap-3 sm:grid-cols-3">
                    <div className="bg-muted/35 rounded-lg p-3">
                      <p className="text-muted-foreground text-[11px]">
                        {isCreditCard ? "Outstanding balance" : "Current balance"}
                      </p>
                      <p className="mt-1 text-lg font-semibold tabular-nums">
                        <SpendingAmount
                          value={selectedBalance}
                          currency={effectiveSelectedAccount.currency}
                          unit={unitsByCode.get(effectiveSelectedAccount.currency.toUpperCase())}
                        />
                      </p>
                    </div>
                    <div className="bg-muted/35 rounded-lg p-3">
                      <p className="text-muted-foreground text-[11px]">{bounds.label} records</p>
                      <p className="mt-1 text-lg font-semibold tabular-nums">{transactionCount}</p>
                    </div>
                    <div className="bg-muted/35 rounded-lg p-3">
                      <p className="text-muted-foreground text-[11px]">Needs review</p>
                      <p
                        className={cn(
                          "mt-1 text-lg font-semibold tabular-nums",
                          needsReviewCount > 0 && "text-amber-600",
                        )}
                      >
                        {needsReviewCount}
                      </p>
                    </div>
                  </div>

                  {isCreditCard && (
                    <p className="text-muted-foreground mt-3 text-xs">
                      Charges increase the outstanding balance; payments and credits reduce it.
                      Credit limit and statement dates are not stored yet.
                    </p>
                  )}
                  {usesNativeOnlyRewardValue && (
                    <p className="text-muted-foreground mt-3 text-xs">
                      Shown in native points; no fixed cash value is assumed.
                    </p>
                  )}
                  {selectedValuationWarnings.length > 0 && (
                    <p className="mt-3 text-xs text-amber-700 dark:text-amber-400">
                      {selectedValuationWarnings.join(" · ")}
                    </p>
                  )}
                </section>

                {transactionsLoading || unitsLoading ? (
                  <Skeleton className="h-40 rounded-xl" />
                ) : (
                  <CalendarNativeSummary
                    label={`${bounds.label} cash flow`}
                    transactions={transactions}
                    accounts={[effectiveSelectedAccount]}
                    unitsByCode={unitsByCode}
                  />
                )}

                <section className="bg-card rounded-xl border p-4">
                  <div className="mb-3 flex items-center justify-between gap-3">
                    <div>
                      <h3 className="text-sm font-medium">Recent this month</h3>
                      <p className="text-muted-foreground mt-0.5 text-xs">
                        Human transaction records, not individual accounting rows
                      </p>
                    </div>
                    {transactionCount > 0 && (
                      <Button size="sm" variant="ghost" asChild>
                        <Link
                          to={`/spending/transactions?accounts=${encodeURIComponent(effectiveSelectedAccount.id)}&from=${bounds.firstDateKey}&to=${bounds.lastDateKey}`}
                        >
                          View all
                        </Link>
                      </Button>
                    )}
                  </div>
                  {transactionsLoading ? (
                    <Skeleton className="h-32 rounded-lg" />
                  ) : latestTransactions.length === 0 ? (
                    <p className="text-muted-foreground rounded-lg border border-dashed px-3 py-8 text-center text-xs">
                      No transactions in {bounds.label}.
                    </p>
                  ) : (
                    <div className="divide-y">
                      {latestTransactions.map((transaction) => {
                        const text = getTransactionTextDisplay(transaction);
                        return (
                          <Link
                            key={transaction.id}
                            to={`/spending/transactions?accounts=${encodeURIComponent(effectiveSelectedAccount.id)}&q=${encodeURIComponent(text.merchant ?? text.name ?? text.notes ?? "")}`}
                            className="hover:bg-muted/40 flex items-center gap-3 px-2 py-3 transition-colors"
                          >
                            <span className="bg-muted flex size-8 shrink-0 items-center justify-center rounded-full">
                              <Icons.ReceiptText className="text-muted-foreground size-4" />
                            </span>
                            <span className="min-w-0 flex-1">
                              <span className="block truncate text-sm font-medium">
                                {text.merchant ?? text.name ?? text.notes ?? "Untitled transaction"}
                              </span>
                              {text.name && text.name !== text.merchant && (
                                <span className="text-muted-foreground block truncate text-xs">
                                  {text.name}
                                </span>
                              )}
                            </span>
                            <TransactionNativeAmounts
                              activities={transaction.activities}
                              accounts={[effectiveSelectedAccount]}
                              unitsByCode={unitsByCode}
                              className="shrink-0 text-sm font-medium tabular-nums"
                            />
                          </Link>
                        );
                      })}
                    </div>
                  )}
                </section>
              </div>
            )}
          </div>
        )}
      </PageContent>
    </Page>
  );
}
