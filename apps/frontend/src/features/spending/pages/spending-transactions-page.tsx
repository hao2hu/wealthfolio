import { Button, Icons, Page, PageContent, PageHeader } from "@wealthfolio/ui";
import { useRef } from "react";
import { Link } from "react-router-dom";

import {
  SpendingTransactionsTab,
  type SpendingTransactionsTabHandle,
} from "../components/spending-transactions-tab";
import { SpendingWorkspaceNav } from "../components/spending-workspace-nav";

export default function SpendingTransactionsPage() {
  const transactionsRef = useRef<SpendingTransactionsTabHandle | null>(null);

  const actions = (
    <div className="flex items-center gap-2">
      <Button variant="outline" size="sm" className="px-2 sm:px-3" asChild>
        <Link to="/import">
          <Icons.Import className="size-4 sm:mr-2" aria-hidden="true" />
          <span className="sr-only sm:not-sr-only">Import</span>
        </Link>
      </Button>
      <Button
        size="sm"
        className="px-2 sm:px-3"
        aria-label="Add transaction"
        onClick={() => transactionsRef.current?.openAddForm()}
      >
        <Icons.Plus className="size-4 sm:mr-2" aria-hidden="true" />
        <span className="sr-only sm:not-sr-only">Add transaction</span>
      </Button>
    </div>
  );

  return (
    <Page>
      <PageHeader heading="Transactions" actions={actions} />
      <PageContent className="space-y-4 pb-4">
        <SpendingWorkspaceNav />
        <SpendingTransactionsTab ref={transactionsRef} />
      </PageContent>
    </Page>
  );
}
