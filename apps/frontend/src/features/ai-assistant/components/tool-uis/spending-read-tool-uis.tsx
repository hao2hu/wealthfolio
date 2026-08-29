import { useBalancePrivacy } from "@/hooks/use-balance-privacy";
import type { ToolCallMessagePartProps } from "@assistant-ui/react";
import { makeAssistantToolUI } from "@assistant-ui/react";
import { Badge, Card, CardContent, CardHeader, CardTitle, Skeleton } from "@wealthfolio/ui";
import { memo } from "react";

import { CompactToolCard } from "./shared";

interface DisplayArgs {
  displayMode?: "compact" | "full";
}

interface QuerySpendingArgs extends DisplayArgs {
  from: string;
  to: string;
}

interface SpendingMetricValues {
  netSpending?: string;
  transactionCount?: number;
  activityCount?: number;
}

interface SpendingQueryOutput {
  semanticVersion: string;
  reportingUnit: string;
  overall: SpendingMetricValues;
  coverage: {
    coverageRatio: number;
    excludedActivityCount: number;
    missingConversions: string[];
  };
}

interface UpcomingScheduleAmount {
  amount: string;
  unit: string;
}

interface UpcomingSchedule {
  id: string;
  name: string;
  status: string;
  nextOccurrence: string;
  needsReview: boolean;
  amounts: UpcomingScheduleAmount[];
}

function parseResult<T>(result: unknown): T | null {
  if (!result) return null;
  if (typeof result === "string") {
    try {
      return parseResult<T>(JSON.parse(result));
    } catch {
      return null;
    }
  }
  if (typeof result !== "object") return null;
  const candidate = result as Record<string, unknown>;
  if (candidate.data && typeof candidate.data === "object") return candidate.data as T;
  return candidate as T;
}

function LoadingCard() {
  return (
    <Card>
      <CardContent className="space-y-3 py-4">
        <Skeleton className="h-5 w-44" />
        <Skeleton className="h-14 w-full" />
      </CardContent>
    </Card>
  );
}

function ErrorCard({ message }: { message: string }) {
  return (
    <Card className="border-destructive/30 bg-destructive/5">
      <CardContent className="text-destructive py-4 text-sm font-medium">{message}</CardContent>
    </Card>
  );
}

type QueryProps = ToolCallMessagePartProps<QuerySpendingArgs, SpendingQueryOutput>;

export const QuerySpendingToolUIContent = memo(function QuerySpendingToolUIContent({
  args,
  result,
  status,
}: QueryProps) {
  const { isBalanceHidden } = useBalancePrivacy();
  const output = parseResult<SpendingQueryOutput>(result);
  if (status?.type === "running") return <LoadingCard />;
  if (!output) return <ErrorCard message="Could not load the spending report." />;
  if (args.displayMode === "compact") {
    return <CompactToolCard label="Spending report loaded" />;
  }

  const coveragePercent = Math.round(output.coverage.coverageRatio * 100);
  return (
    <Card className="bg-muted/40 border-primary/10">
      <CardHeader className="pb-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <CardTitle className="text-base">Spending report</CardTitle>
          <Badge variant="outline">{output.semanticVersion}</Badge>
        </div>
        <p className="text-muted-foreground text-sm">
          {args.from} to {args.to}
        </p>
      </CardHeader>
      <CardContent className="space-y-3">
        <div className="grid grid-cols-2 gap-3 text-sm sm:grid-cols-3">
          <div>
            <p className="text-muted-foreground">Net spending</p>
            <p className="font-mono font-medium">
              {isBalanceHidden ? "••••••" : (output.overall.netSpending ?? "—")}{" "}
              {output.reportingUnit}
            </p>
          </div>
          <div>
            <p className="text-muted-foreground">Transactions</p>
            <p className="font-medium">{output.overall.transactionCount ?? 0}</p>
          </div>
          <div>
            <p className="text-muted-foreground">Activities</p>
            <p className="font-medium">{output.overall.activityCount ?? 0}</p>
          </div>
        </div>
        <p className="text-muted-foreground text-xs">
          Conversion coverage {coveragePercent}%
          {output.coverage.excludedActivityCount > 0
            ? ` · ${output.coverage.excludedActivityCount} excluded · ${output.coverage.missingConversions.join(", ")}`
            : ""}
        </p>
      </CardContent>
    </Card>
  );
});

type UpcomingProps = ToolCallMessagePartProps<DisplayArgs, UpcomingSchedule[]>;

export const UpcomingSpendingSchedulesToolUIContent = memo(
  function UpcomingSpendingSchedulesToolUIContent({ args, result, status }: UpcomingProps) {
    const { isBalanceHidden } = useBalancePrivacy();
    const schedules = parseResult<UpcomingSchedule[]>(result);
    if (status?.type === "running") return <LoadingCard />;
    if (!schedules) return <ErrorCard message="Could not load recurring schedules." />;
    if (args.displayMode === "compact") {
      return <CompactToolCard label={`${schedules.length} recurring schedules loaded`} />;
    }

    return (
      <Card className="bg-muted/40 border-primary/10">
        <CardHeader className="pb-3">
          <div className="flex items-center justify-between gap-2">
            <CardTitle className="text-base">Upcoming recurring schedules</CardTitle>
            <Badge variant="outline">{schedules.length}</Badge>
          </div>
        </CardHeader>
        <CardContent className="space-y-2">
          {schedules.length === 0 && (
            <p className="text-muted-foreground text-sm">No upcoming schedules.</p>
          )}
          {schedules.map((schedule) => (
            <div
              className="border-border/60 flex items-center justify-between gap-3 rounded-md border p-3 text-sm"
              key={schedule.id}
            >
              <div>
                <p className="font-medium">{schedule.name}</p>
                <p className="text-muted-foreground">Next: {schedule.nextOccurrence}</p>
              </div>
              <div className="text-right">
                {schedule.amounts.map((amount, index) => (
                  <p className="font-mono font-medium" key={`${amount.unit}-${index}`}>
                    {isBalanceHidden ? "••••••" : amount.amount} {amount.unit}
                  </p>
                ))}
                {schedule.needsReview && <p className="text-destructive text-xs">Needs review</p>}
              </div>
            </div>
          ))}
        </CardContent>
      </Card>
    );
  },
);

export const QuerySpendingToolUI = makeAssistantToolUI<QuerySpendingArgs, SpendingQueryOutput>({
  toolName: "query_spending",
  render: (props) => <QuerySpendingToolUIContent {...props} />,
});

export const UpcomingSpendingSchedulesToolUI = makeAssistantToolUI<DisplayArgs, UpcomingSchedule[]>(
  {
    toolName: "list_upcoming_spending_schedules",
    render: (props) => <UpcomingSpendingSchedulesToolUIContent {...props} />,
  },
);
