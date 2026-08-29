import { useAccounts } from "@/hooks/use-accounts";
import { AccountPurpose, defaultGroupForAccountType } from "@/lib/constants";
import {
  Badge,
  Button,
  Card,
  CardContent,
  EmptyPlaceholder,
  Icons,
  Page,
  PageContent,
  PageHeader,
  Skeleton,
} from "@wealthfolio/ui";
import { Link } from "react-router-dom";

import { SpendingWorkspaceNav } from "../components/spending-workspace-nav";
import { useSpendingSettings } from "../hooks/use-spending-settings";

export default function SpendingAccountsPage() {
  const { accountIds } = useSpendingSettings();
  const { accounts, isLoading } = useAccounts({
    filterActive: false,
    includeArchived: true,
    accountPurpose: AccountPurpose.SPENDING,
  });
  const selectedAccounts = accounts.filter((account) => accountIds.includes(account.id));

  return (
    <Page>
      <PageHeader heading="Spending accounts" />
      <PageContent className="space-y-5">
        <SpendingWorkspaceNav />
        <div>
          <h2 className="font-serif text-xl font-medium">Accounts in this workspace</h2>
          <p className="text-muted-foreground mt-1 text-sm">
            Cash and credit-card accounts included in spending reports and transaction search.
          </p>
        </div>

        {isLoading ? (
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
            {Array.from({ length: 6 }).map((_, index) => (
              <Skeleton key={index} className="h-32 rounded-xl" />
            ))}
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
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
            {selectedAccounts.map((account) => (
              <Card key={account.id} className="h-full">
                <CardContent className="flex h-full flex-col gap-4 p-5">
                  <div className="flex items-start justify-between gap-3">
                    <div className="bg-muted flex size-10 items-center justify-center rounded-full">
                      <Icons.Wallet className="size-5" aria-hidden="true" />
                    </div>
                    <Badge variant={account.isArchived ? "outline" : "secondary"}>
                      {account.isArchived ? "Archived" : "Active"}
                    </Badge>
                  </div>
                  <div className="min-w-0">
                    <h3 className="truncate font-medium">{account.name}</h3>
                    <p className="text-muted-foreground mt-1 text-xs">
                      {defaultGroupForAccountType(account.accountType)} · {account.currency}
                    </p>
                  </div>
                  <div className="mt-auto flex flex-wrap gap-2">
                    <Button size="sm" asChild>
                      <Link
                        to={`/spending/transactions?accounts=${encodeURIComponent(account.id)}`}
                      >
                        Transactions
                      </Link>
                    </Button>
                    <Button size="sm" variant="outline" asChild>
                      <Link to={`/accounts/${account.id}`}>Account details</Link>
                    </Button>
                  </div>
                </CardContent>
              </Card>
            ))}
          </div>
        )}
      </PageContent>
    </Page>
  );
}
