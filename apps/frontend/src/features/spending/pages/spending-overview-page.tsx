import { Page, PageContent, PageHeader } from "@wealthfolio/ui";

import SpendingTabContent from "../components/spending-tab-content";
import { SpendingWorkspaceNav } from "../components/spending-workspace-nav";
import { UpcomingRecurringPanel } from "../components/upcoming-recurring-panel";

export default function SpendingOverviewPage() {
  return (
    <Page>
      <PageHeader heading="Spending" />
      <PageContent withPadding={false}>
        <div className="px-4 pt-3 md:px-6 lg:px-8">
          <SpendingWorkspaceNav />
          <div className="mt-4">
            <UpcomingRecurringPanel />
          </div>
        </div>
        <SpendingTabContent />
      </PageContent>
    </Page>
  );
}
