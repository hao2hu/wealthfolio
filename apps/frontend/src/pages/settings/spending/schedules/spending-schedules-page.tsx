import { zodResolver } from "@hookform/resolvers/zod";
import { addDays, format } from "date-fns";
import { useForm } from "react-hook-form";
import { Navigate } from "react-router-dom";
import { z } from "zod";

import {
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@wealthfolio/ui";

import { useAccounts } from "@/hooks/use-accounts";
import { useSettings } from "@/hooks/use-settings";
import { AccountPurpose } from "@/lib/constants";
import { useSpendingLabels } from "@/features/spending/hooks/use-spending-labels";
import {
  useScheduleOccurrences,
  useSpendingScheduleMutations,
  useSpendingSchedules,
} from "@/features/spending/hooks/use-spending-schedules";
import { useSpendingSettings } from "@/features/spending/hooks/use-spending-settings";
import type { ScheduleActivityTemplate } from "@/features/spending/types/schedule";

import { SpendingBackLink } from "../components/spending-back-link";

const schema = z.object({
  name: z.string().trim().min(1, "Name is required."),
  accountId: z.string().min(1, "Account is required."),
  activityType: z.enum(["WITHDRAWAL", "DEPOSIT", "FEE", "TRANSFER_OUT"]),
  amount: z.string().refine((value) => Number(value) > 0, "Amount must be positive."),
  currency: z.string().min(1),
  frequency: z.enum(["daily", "weekly", "monthly", "yearly"]),
  interval: z.coerce.number().int().min(1).max(365),
  startDate: z.string().min(1),
  endDate: z.string().optional(),
  labelId: z.string().optional(),
  notes: z.string().optional(),
});

type FormValues = z.infer<typeof schema>;

function roleFor(activityType: FormValues["activityType"]): ScheduleActivityTemplate["role"] {
  if (activityType === "DEPOSIT") return "receipt";
  if (activityType === "FEE") return "fee";
  if (activityType === "TRANSFER_OUT") return "transfer_out";
  return "payment";
}

export default function SpendingSchedulesPage() {
  const { isEnabled, isLoading: settingsLoading } = useSpendingSettings();
  const { data: settings } = useSettings();
  const { accounts } = useAccounts({ accountPurpose: AccountPurpose.SPENDING });
  const { data: labels = [] } = useSpendingLabels();
  const { data: schedules = [] } = useSpendingSchedules();
  const through = format(addDays(new Date(), 90), "yyyy-MM-dd");
  const { data: occurrences = [], refetch: refreshOccurrences } = useScheduleOccurrences(through);
  const { create, generate, skip, setStatus } = useSpendingScheduleMutations();
  const today = format(new Date(), "yyyy-MM-dd");
  const timezone = settings?.timezone || Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";

  const form = useForm<FormValues>({
    resolver: zodResolver(schema),
    defaultValues: {
      name: "",
      accountId: "",
      activityType: "WITHDRAWAL",
      amount: "",
      currency: settings?.baseCurrency ?? "USD",
      frequency: "monthly",
      interval: 1,
      startDate: today,
      endDate: "",
      labelId: "",
      notes: "",
    },
  });

  if (!settingsLoading && !isEnabled) {
    return <Navigate to="/settings/spending" replace />;
  }

  const submit = form.handleSubmit(async (values) => {
    await create.mutateAsync({
      id: null,
      name: values.name,
      timezone,
      frequency: values.frequency,
      interval: values.interval,
      startDate: values.startDate,
      endDate: values.endDate || null,
      template: {
        title: values.name,
        memo: values.notes || null,
        activities: [
          {
            accountId: values.accountId,
            activityType: values.activityType,
            subtype: null,
            amount: values.amount,
            currency: values.currency,
            notes: values.notes || null,
            role: roleFor(values.activityType),
            categoryAssignments: [],
          },
        ],
        labelIds: values.labelId ? [values.labelId] : [],
      },
      predecessorId: null,
      sourceSystem: null,
      sourceRecordId: null,
      needsReview: false,
      reviewReason: null,
    });
    form.reset({ ...values, name: "", amount: "", notes: "" });
    await refreshOccurrences();
  });

  return (
    <div className="space-y-6">
      <SpendingBackLink />
      <header>
        <h1 className="text-2xl font-semibold tracking-tight">Recurring schedules</h1>
        <p className="text-muted-foreground mt-1 max-w-2xl text-sm">
          Schedules keep future spending explicit. Generating an occurrence creates a pending
          transaction; it does not affect balances until posted.
        </p>
      </header>

      <div className="grid gap-4 xl:grid-cols-[minmax(0,420px)_1fr]">
        <Card>
          <CardHeader>
            <CardTitle className="text-base">New schedule</CardTitle>
            <CardDescription>Daily through yearly intervals use the app timezone.</CardDescription>
          </CardHeader>
          <CardContent>
            <Form {...form}>
              <form className="space-y-4" onSubmit={submit}>
                <FormField
                  control={form.control}
                  name="name"
                  render={({ field }) => (
                    <FormItem>
                      <FormLabel>Name</FormLabel>
                      <FormControl>
                        <Input placeholder="Rent" {...field} />
                      </FormControl>
                      <FormMessage />
                    </FormItem>
                  )}
                />
                <FormField
                  control={form.control}
                  name="accountId"
                  render={({ field }) => (
                    <FormItem>
                      <FormLabel>Account</FormLabel>
                      <Select
                        value={field.value}
                        onValueChange={(value) => {
                          field.onChange(value);
                          const account = accounts.find((item) => item.id === value);
                          if (account) form.setValue("currency", account.currency);
                        }}
                      >
                        <FormControl>
                          <SelectTrigger>
                            <SelectValue placeholder="Select an account" />
                          </SelectTrigger>
                        </FormControl>
                        <SelectContent>
                          {accounts.map((account) => (
                            <SelectItem key={account.id} value={account.id}>
                              {account.name} · {account.currency}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                      <FormMessage />
                    </FormItem>
                  )}
                />
                <div className="grid grid-cols-2 gap-3">
                  <FormField
                    control={form.control}
                    name="activityType"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Flow</FormLabel>
                        <Select value={field.value} onValueChange={field.onChange}>
                          <FormControl>
                            <SelectTrigger>
                              <SelectValue />
                            </SelectTrigger>
                          </FormControl>
                          <SelectContent>
                            <SelectItem value="WITHDRAWAL">Expense</SelectItem>
                            <SelectItem value="DEPOSIT">Income</SelectItem>
                            <SelectItem value="FEE">Fee</SelectItem>
                            <SelectItem value="TRANSFER_OUT">Transfer out</SelectItem>
                          </SelectContent>
                        </Select>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                  <FormField
                    control={form.control}
                    name="amount"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Amount ({form.watch("currency")})</FormLabel>
                        <FormControl>
                          <Input inputMode="decimal" placeholder="100.00" {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                </div>
                <div className="grid grid-cols-[1fr_90px] gap-3">
                  <FormField
                    control={form.control}
                    name="frequency"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Frequency</FormLabel>
                        <Select value={field.value} onValueChange={field.onChange}>
                          <FormControl>
                            <SelectTrigger>
                              <SelectValue />
                            </SelectTrigger>
                          </FormControl>
                          <SelectContent>
                            <SelectItem value="daily">Daily</SelectItem>
                            <SelectItem value="weekly">Weekly</SelectItem>
                            <SelectItem value="monthly">Monthly</SelectItem>
                            <SelectItem value="yearly">Yearly</SelectItem>
                          </SelectContent>
                        </Select>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                  <FormField
                    control={form.control}
                    name="interval"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Every</FormLabel>
                        <FormControl>
                          <Input type="number" min={1} {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                </div>
                <div className="grid grid-cols-2 gap-3">
                  <FormField
                    control={form.control}
                    name="startDate"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Starts</FormLabel>
                        <FormControl>
                          <Input type="date" {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                  <FormField
                    control={form.control}
                    name="endDate"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Ends (optional)</FormLabel>
                        <FormControl>
                          <Input type="date" {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                </div>
                <FormField
                  control={form.control}
                  name="labelId"
                  render={({ field }) => (
                    <FormItem>
                      <FormLabel>Label (optional)</FormLabel>
                      <Select
                        value={field.value || "none"}
                        onValueChange={(value) => field.onChange(value === "none" ? "" : value)}
                      >
                        <FormControl>
                          <SelectTrigger>
                            <SelectValue placeholder="No label" />
                          </SelectTrigger>
                        </FormControl>
                        <SelectContent>
                          <SelectItem value="none">No label</SelectItem>
                          {labels.map((label) => (
                            <SelectItem key={label.id} value={label.id}>
                              {label.name}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                      <FormMessage />
                    </FormItem>
                  )}
                />
                <FormField
                  control={form.control}
                  name="notes"
                  render={({ field }) => (
                    <FormItem>
                      <FormLabel>Note (optional)</FormLabel>
                      <FormControl>
                        <Input placeholder="Lease renewal in September" {...field} />
                      </FormControl>
                      <FormMessage />
                    </FormItem>
                  )}
                />
                <Button type="submit" disabled={create.isPending}>
                  Create schedule
                </Button>
              </form>
            </Form>
          </CardContent>
        </Card>

        <div className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle className="text-base">Schedules</CardTitle>
              <CardDescription>
                {timezone} · upcoming horizon through {through}
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-3">
              {schedules.length === 0 && (
                <p className="text-muted-foreground text-sm">No recurring schedules yet.</p>
              )}
              {schedules.map((schedule) => (
                <div key={schedule.id} className="border-border rounded-md border p-3">
                  <div className="flex items-start justify-between gap-3">
                    <div>
                      <div className="font-medium">{schedule.name}</div>
                      <div className="text-muted-foreground text-xs">
                        Every {schedule.interval > 1 ? `${schedule.interval} ` : ""}
                        {schedule.frequency} · next {schedule.nextOccurrence}
                      </div>
                    </div>
                    <Badge variant="outline">{schedule.status}</Badge>
                  </div>
                  <div className="mt-3 flex gap-2">
                    {schedule.status !== "ended" && (
                      <Button
                        size="sm"
                        variant="outline"
                        onClick={() =>
                          setStatus.mutate({
                            id: schedule.id,
                            status: schedule.status === "paused" ? "active" : "paused",
                          })
                        }
                      >
                        {schedule.status === "paused" ? "Resume" : "Pause"}
                      </Button>
                    )}
                    {schedule.status !== "ended" && (
                      <Button
                        size="sm"
                        variant="ghost"
                        onClick={() => setStatus.mutate({ id: schedule.id, status: "ended" })}
                      >
                        Stop
                      </Button>
                    )}
                  </div>
                </div>
              ))}
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle className="text-base">Upcoming occurrences</CardTitle>
              <CardDescription>
                Generate creates a pending SpendingRecord; Skip remains auditable.
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-2">
              {occurrences.length === 0 && (
                <p className="text-muted-foreground text-sm">No occurrences in this horizon.</p>
              )}
              {occurrences.map((occurrence) => {
                const schedule = schedules.find((item) => item.id === occurrence.scheduleId);
                return (
                  <div
                    key={occurrence.id}
                    className="border-border flex items-center justify-between gap-3 rounded-md border px-3 py-2"
                  >
                    <div>
                      <div className="text-sm font-medium">{schedule?.name ?? "Schedule"}</div>
                      <div className="text-muted-foreground text-xs">
                        {occurrence.scheduledFor} · {occurrence.status}
                      </div>
                    </div>
                    {occurrence.status === "upcoming" && (
                      <div className="flex gap-2">
                        <Button
                          size="sm"
                          onClick={() => generate.mutate(occurrence.id)}
                          disabled={generate.isPending}
                        >
                          Generate pending
                        </Button>
                        <Button
                          size="sm"
                          variant="ghost"
                          onClick={() => skip.mutate(occurrence.id)}
                        >
                          Skip
                        </Button>
                      </div>
                    )}
                  </div>
                );
              })}
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  );
}
