import { updateToolResult } from "@/adapters";
import { useSpendingScheduleMutations } from "@/features/spending/hooks/use-spending-schedules";
import type { NewSpendingSchedule } from "@/features/spending/types/schedule";
import { useBalancePrivacy } from "@/hooks/use-balance-privacy";
import type { ToolCallMessagePartProps } from "@assistant-ui/react";
import { makeAssistantToolUI } from "@assistant-ui/react";
import { Badge, Button, Card, CardContent, CardHeader, CardTitle, Skeleton } from "@wealthfolio/ui";
import { Icons } from "@wealthfolio/ui/components/ui/icons";
import { memo, useCallback, useMemo, useState } from "react";
import { Link } from "react-router-dom";

import { useRuntimeContext } from "../../hooks/use-runtime-context";

interface DraftSpendingScheduleArgs {
  name: string;
  frequency: string;
  interval?: number;
  startDate: string;
  endDate?: string;
}

interface DraftValidationError {
  field: string;
  message: string;
}

interface DraftValidation {
  isValid: boolean;
  missingFields: string[];
  errors: DraftValidationError[];
}

interface DraftAccountOption {
  id: string;
  name: string;
  currency: string;
}

interface DraftScheduleActivity {
  accountId?: string | null;
  accountName?: string | null;
  activityType: string;
  subtype?: string | null;
  amount: string;
  currency: string;
  notes?: string | null;
  role: NewSpendingSchedule["template"]["activities"][number]["role"];
  categoryAssignments: [];
}

interface ScheduleDraft extends Omit<NewSpendingSchedule, "template"> {
  template: Omit<NewSpendingSchedule["template"], "activities"> & {
    activities: DraftScheduleActivity[];
  };
}

interface DraftSpendingScheduleOutput {
  draft: ScheduleDraft;
  validation: DraftValidation;
  availableAccounts: DraftAccountOption[];
  confirmationRequired: true;
  submitted?: boolean;
  createdScheduleId?: string;
  createdAt?: string;
}

function schedulePayload(draft: ScheduleDraft): NewSpendingSchedule | undefined {
  if (draft.template.activities.some((activity) => !activity.accountId)) return undefined;
  return {
    ...draft,
    template: {
      ...draft.template,
      activities: draft.template.activities.map(({ accountName: _accountName, ...activity }) => ({
        ...activity,
        accountId: activity.accountId!,
      })),
    },
  };
}

function frequencyLabel(frequency: string, interval: number): string {
  const unit = interval === 1 ? frequency.replace(/ly$/, "") : frequency.replace(/ly$/, "s");
  return interval === 1 ? frequency : `every ${interval} ${unit}`;
}

type Props = ToolCallMessagePartProps<DraftSpendingScheduleArgs, DraftSpendingScheduleOutput>;

export function DraftSpendingScheduleToolUIContent({ result, status, toolCallId }: Props) {
  const runtime = useRuntimeContext();
  const { isBalanceHidden } = useBalancePrivacy();
  const { create } = useSpendingScheduleMutations();
  const [createdScheduleId, setCreatedScheduleId] = useState<string>();
  const output = result;
  const payload = useMemo(
    () => (output?.validation.isValid ? schedulePayload(output.draft) : undefined),
    [output],
  );
  const submitted = Boolean(output?.submitted || createdScheduleId);

  const confirm = useCallback(async () => {
    if (!payload) return;
    try {
      const created = await create.mutateAsync(payload);
      setCreatedScheduleId(created.id);
      if (runtime.currentThreadId && toolCallId) {
        await updateToolResult({
          threadId: runtime.currentThreadId,
          toolCallId,
          resultPatch: {
            submitted: true,
            createdScheduleId: created.id,
            createdAt: new Date().toISOString(),
          },
        });
      }
    } catch (error) {
      // The schedule mutation already presents its failure toast. A result-patch
      // failure must leave the card reviewable instead of crashing the thread.
      console.error("Failed to confirm schedule draft:", error);
    }
  }, [create, payload, runtime.currentThreadId, toolCallId]);

  if (status?.type === "running") {
    return (
      <Card>
        <CardContent className="space-y-3 py-4">
          <Skeleton className="h-5 w-44" />
          <Skeleton className="h-14 w-full" />
        </CardContent>
      </Card>
    );
  }

  if (status?.type === "incomplete" || !output) {
    return (
      <Card className="border-destructive/30 bg-destructive/5">
        <CardContent className="text-destructive py-4 text-sm font-medium">
          Could not prepare the recurring schedule draft.
        </CardContent>
      </Card>
    );
  }

  if (submitted) {
    return (
      <Card className="border-emerald-500/30 bg-emerald-500/5">
        <CardContent className="flex items-center justify-between gap-3 py-4">
          <div>
            <p className="font-medium">Recurring schedule created</p>
            <p className="text-muted-foreground text-sm">{output.draft.name}</p>
          </div>
          <Button asChild size="sm" variant="outline">
            <Link to="/settings/spending/schedules">View schedules</Link>
          </Button>
        </CardContent>
      </Card>
    );
  }

  const { draft, validation } = output;
  return (
    <Card className="bg-muted/40 border-primary/10">
      <CardHeader className="pb-3">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <CardTitle className="text-base">Review recurring schedule</CardTitle>
            <p className="text-muted-foreground mt-1 text-sm">{draft.name}</p>
          </div>
          <Badge variant="outline">Draft · confirmation required</Badge>
        </div>
      </CardHeader>
      <CardContent className="space-y-4">
        <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
          <div>
            <dt className="text-muted-foreground">Repeats</dt>
            <dd className="font-medium capitalize">
              {frequencyLabel(draft.frequency, draft.interval)}
            </dd>
          </div>
          <div>
            <dt className="text-muted-foreground">Timezone</dt>
            <dd className="font-medium">{draft.timezone}</dd>
          </div>
          <div>
            <dt className="text-muted-foreground">Starts</dt>
            <dd className="font-medium">{draft.startDate}</dd>
          </div>
          <div>
            <dt className="text-muted-foreground">Ends</dt>
            <dd className="font-medium">{draft.endDate || "No end date"}</dd>
          </div>
        </dl>

        <div className="space-y-2">
          {draft.template.activities.map((activity, index) => (
            <div
              className="border-border/60 flex items-center justify-between gap-3 rounded-md border p-3 text-sm"
              key={`${activity.accountId ?? "missing"}-${activity.activityType}-${index}`}
            >
              <div>
                <p className="font-medium">{activity.accountName || "Account required"}</p>
                <p className="text-muted-foreground">
                  {activity.activityType.replaceAll("_", " ")}
                </p>
              </div>
              <p className="font-mono font-medium">
                {isBalanceHidden ? "••••••" : activity.amount} {activity.currency}
              </p>
            </div>
          ))}
        </div>

        {draft.template.memo && (
          <p className="text-muted-foreground text-sm">{draft.template.memo}</p>
        )}

        {!validation.isValid && (
          <div className="border-destructive/30 bg-destructive/5 rounded-md border p-3 text-sm">
            <p className="text-destructive font-medium">This draft needs more information.</p>
            {[...validation.missingFields, ...validation.errors.map((error) => error.message)].map(
              (message) => (
                <p className="text-muted-foreground mt-1" key={message}>
                  {message}
                </p>
              ),
            )}
          </div>
        )}

        <div className="border-border/60 flex justify-end gap-2 border-t pt-4">
          <Button asChild type="button" size="sm" variant="ghost">
            <Link to="/settings/spending/schedules">Open schedule editor</Link>
          </Button>
          <Button
            type="button"
            size="sm"
            disabled={!payload || create.isPending}
            onClick={() => void confirm()}
          >
            {create.isPending && <Icons.Spinner className="mr-2 h-4 w-4 animate-spin" />}
            Confirm and create
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}

const Content = memo(DraftSpendingScheduleToolUIContent);

export const DraftSpendingScheduleToolUI = makeAssistantToolUI<
  DraftSpendingScheduleArgs,
  DraftSpendingScheduleOutput
>({
  toolName: "draft_spending_schedule",
  render: (props) => <Content {...props} />,
});
