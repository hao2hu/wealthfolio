import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  Badge,
  Button,
  Icons,
  Input,
  Label,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Sheet,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  Textarea,
  useDateFormatting,
} from "@wealthfolio/ui";
import { useState } from "react";
import { toast } from "sonner";

import type { Account } from "@/lib/types";
import { QueryKeys } from "@/lib/query-keys";
import { formatDateTime } from "@/lib/utils";

import {
  createSpendingMerchant,
  listSpendingMerchants,
  setSpendingRecordMerchant,
  updateSpendingRecord,
} from "../adapters/spending-records";
import { getCashActivityLabel, getEffectiveCashActivityType } from "../lib/constants";
import {
  getTransactionTextDisplay,
  getTransferLinkStatus,
  isTransferCashActivity,
} from "../lib/transactions-helpers";
import type { SpendingTransactionSummary } from "../types/cash-activity";
import type { SpendingUnit } from "../types/unit";
import { TransactionNativeAmounts } from "./spending-amount";

interface TransactionDetailsDialogProps {
  transaction: SpendingTransactionSummary | null;
  accounts: Account[];
  unitsByCode: ReadonlyMap<string, SpendingUnit>;
  appTimezone?: string;
  onOpenChange: (open: boolean) => void;
}

const NO_MERCHANT = "__none__";
const NEW_MERCHANT = "__new__";

function TransactionDetailsForm({
  transaction,
  onCancel,
  onSaved,
}: {
  transaction: SpendingTransactionSummary;
  onCancel: () => void;
  onSaved: () => void;
}) {
  const queryClient = useQueryClient();
  const [title, setTitle] = useState(transaction.title ?? "");
  const [memo, setMemo] = useState(transaction.memo ?? "");
  const [merchantChoice, setMerchantChoice] = useState(transaction.merchantId ?? NO_MERCHANT);
  const [newMerchantName, setNewMerchantName] = useState("");
  const merchantsQuery = useQuery({
    queryKey: [QueryKeys.SPENDING_MERCHANTS],
    queryFn: listSpendingMerchants,
  });
  const mutation = useMutation({
    mutationFn: async () => {
      let merchantId: string | null;
      if (merchantChoice === NEW_MERCHANT) {
        const merchant = await createSpendingMerchant(newMerchantName.trim());
        merchantId = merchant.id;
      } else {
        merchantId = merchantChoice === NO_MERCHANT ? null : merchantChoice;
      }

      if (merchantId !== (transaction.merchantId ?? null)) {
        await setSpendingRecordMerchant(transaction.id, merchantId);
      }

      return updateSpendingRecord(transaction.id, {
        title: title.trim() || null,
        memo: memo.trim() || null,
      });
    },
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: [QueryKeys.SPENDING_TRANSACTIONS] }),
        queryClient.invalidateQueries({ queryKey: [QueryKeys.SPENDING_MERCHANTS] }),
      ]);
      toast.success("Transaction details updated.");
      onSaved();
    },
    onError: () => toast.error("Failed to update transaction details."),
  });

  return (
    <>
      <div className="flex-1 space-y-4 overflow-y-auto px-5 py-4 sm:px-6">
        <div className="space-y-2">
          <Label htmlFor="spending-transaction-merchant">Merchant</Label>
          <Select value={merchantChoice} onValueChange={setMerchantChoice}>
            <SelectTrigger id="spending-transaction-merchant">
              <SelectValue
                placeholder={merchantsQuery.isLoading ? "Loading merchants…" : "Select merchant"}
              />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={NO_MERCHANT}>No merchant</SelectItem>
              {merchantsQuery.data?.map((merchant) => (
                <SelectItem key={merchant.id} value={merchant.id}>
                  {merchant.canonicalName}
                </SelectItem>
              ))}
              <SelectItem value={NEW_MERCHANT}>Create new merchant…</SelectItem>
            </SelectContent>
          </Select>
          {merchantChoice === NEW_MERCHANT && (
            <Input
              aria-label="New merchant name"
              value={newMerchantName}
              onChange={(event) => setNewMerchantName(event.target.value)}
              placeholder="Canonical merchant name"
              autoFocus
            />
          )}
          <p className="text-muted-foreground text-xs">
            Reuse a canonical merchant when possible. The imported description remains unchanged.
          </p>
          {merchantsQuery.isError && (
            <p className="text-destructive text-xs">Merchant directory could not be loaded.</p>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="spending-transaction-title">Name</Label>
          <Input
            id="spending-transaction-title"
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            placeholder="What was this transaction for?"
          />
        </div>
        <div className="space-y-2">
          <Label htmlFor="spending-transaction-memo">Notes</Label>
          <Textarea
            id="spending-transaction-memo"
            value={memo}
            onChange={(event) => setMemo(event.target.value)}
            placeholder="Add context for you and your reports"
            rows={4}
          />
        </div>
        {transaction.originalDescription && (
          <div className="space-y-1.5">
            <Label>Original imported description</Label>
            <p className="bg-muted/50 text-muted-foreground max-h-32 overflow-auto rounded-md border px-3 py-2 text-xs">
              {transaction.originalDescription}
            </p>
          </div>
        )}
      </div>
      <SheetFooter className="border-t px-5 py-4 sm:px-6">
        <Button variant="outline" onClick={onCancel} disabled={mutation.isPending}>
          Cancel
        </Button>
        <Button
          onClick={() => mutation.mutate()}
          disabled={
            mutation.isPending ||
            merchantsQuery.isError ||
            (merchantChoice === NEW_MERCHANT && !newMerchantName.trim())
          }
        >
          {mutation.isPending ? "Saving…" : "Save details"}
        </Button>
      </SheetFooter>
    </>
  );
}

function TransactionOverview({
  transaction,
  accounts,
  unitsByCode,
  appTimezone,
  onEdit,
}: {
  transaction: SpendingTransactionSummary;
  accounts: Account[];
  unitsByCode: ReadonlyMap<string, SpendingUnit>;
  appTimezone?: string;
  onEdit: () => void;
}) {
  const dateFormatting = useDateFormatting();
  const accountById = new Map(accounts.map((account) => [account.id, account]));
  const text = getTransactionTextDisplay(transaction);
  const primaryText = text.merchant ?? text.name ?? text.notes;
  const formattedDate = formatDateTime(transaction.occurredAt, dateFormatting, appTimezone);

  return (
    <>
      <div className="flex-1 space-y-6 overflow-y-auto px-5 py-4 sm:px-6">
        <section className="rounded-xl border p-4">
          <div className="flex items-start justify-between gap-4">
            <div className="min-w-0">
              <p className="text-muted-foreground text-[11px] font-medium uppercase tracking-wide">
                {formattedDate.date} · {formattedDate.time}
              </p>
              <h3 className="mt-1 truncate font-serif text-xl font-medium">
                {primaryText ?? "Untitled transaction"}
              </h3>
              {text.name && text.name !== primaryText && (
                <p className="text-muted-foreground mt-1 text-sm">{text.name}</p>
              )}
            </div>
            <TransactionNativeAmounts
              activities={transaction.activities}
              accounts={accounts}
              unitsByCode={unitsByCode}
              className="shrink-0 text-base font-semibold tabular-nums"
            />
          </div>
          <div className="mt-3 flex flex-wrap gap-2">
            <Badge variant={transaction.reviewState === "needs_review" ? "outline" : "secondary"}>
              {transaction.reviewState === "needs_review" ? "Needs review" : "Confirmed"}
            </Badge>
            <Badge variant="secondary">
              {transaction.activities.length} accounting{" "}
              {transaction.activities.length === 1 ? "entry" : "entries"}
            </Badge>
          </div>
        </section>

        {(text.notes || transaction.originalDescription) && (
          <section>
            <h4 className="text-sm font-medium">Context</h4>
            <div className="mt-2 space-y-3 rounded-xl border p-4 text-sm">
              {text.notes && (
                <div>
                  <p className="text-muted-foreground text-[11px]">Notes</p>
                  <p className="mt-1 whitespace-pre-wrap">{text.notes}</p>
                </div>
              )}
              {transaction.originalDescription && (
                <div>
                  <p className="text-muted-foreground text-[11px]">Original imported description</p>
                  <p className="text-muted-foreground mt-1 break-words text-xs">
                    {transaction.originalDescription}
                  </p>
                </div>
              )}
            </div>
          </section>
        )}

        <section>
          <div className="flex items-center justify-between gap-3">
            <h4 className="text-sm font-medium">Accounting entries</h4>
            <span className="text-muted-foreground text-xs">Affect balances</span>
          </div>
          <div className="mt-2 space-y-2">
            {transaction.activities.map((activity) => {
              const account = accountById.get(activity.accountId);
              const activityType = getEffectiveCashActivityType(activity);
              const transferStatus = isTransferCashActivity(activity)
                ? getTransferLinkStatus(activity)
                : null;
              return (
                <div key={activity.id} className="flex items-start gap-3 rounded-xl border p-3">
                  <span className="bg-muted flex size-9 shrink-0 items-center justify-center rounded-full">
                    {isTransferCashActivity(activity) ? (
                      <Icons.ArrowRight className="text-muted-foreground size-4" />
                    ) : (
                      <Icons.ReceiptText className="text-muted-foreground size-4" />
                    )}
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-sm font-medium">
                      {getCashActivityLabel(activityType, account?.accountType, activity.subtype)}
                    </p>
                    <p className="text-muted-foreground mt-0.5 truncate text-xs">
                      {account?.name ?? activity.accountId} · {activity.currency}
                    </p>
                    {transferStatus && (
                      <p className="text-muted-foreground mt-1 text-[11px] capitalize">
                        Transfer {transferStatus.replace("_", " ")}
                      </p>
                    )}
                  </div>
                  <TransactionNativeAmounts
                    activities={[activity]}
                    accounts={account ? [account] : []}
                    unitsByCode={unitsByCode}
                    className="shrink-0 text-sm font-medium tabular-nums"
                  />
                </div>
              );
            })}
          </div>
        </section>

        {(transaction.sourceSystem || transaction.sourceRecordId) && (
          <section>
            <h4 className="text-sm font-medium">Provenance</h4>
            <dl className="text-muted-foreground mt-2 grid grid-cols-[7rem_minmax(0,1fr)] gap-x-3 gap-y-2 rounded-xl border p-4 text-xs">
              {transaction.sourceSystem && (
                <>
                  <dt>Source</dt>
                  <dd className="text-foreground break-all">{transaction.sourceSystem}</dd>
                </>
              )}
              {transaction.sourceScope && (
                <>
                  <dt>Scope</dt>
                  <dd className="text-foreground break-all">{transaction.sourceScope}</dd>
                </>
              )}
              {transaction.sourceRecordId && (
                <>
                  <dt>Source record</dt>
                  <dd className="text-foreground break-all">{transaction.sourceRecordId}</dd>
                </>
              )}
            </dl>
          </section>
        )}
      </div>
      <SheetFooter className="border-t px-5 py-4 sm:px-6">
        <Button onClick={onEdit}>
          <Icons.Pencil className="mr-2 size-4" />
          Edit merchant, name, and notes
        </Button>
      </SheetFooter>
    </>
  );
}

function TransactionDetailsContent({
  transaction,
  accounts,
  unitsByCode,
  appTimezone,
  onClose,
}: {
  transaction: SpendingTransactionSummary;
  accounts: Account[];
  unitsByCode: ReadonlyMap<string, SpendingUnit>;
  appTimezone?: string;
  onClose: () => void;
}) {
  const [isEditing, setIsEditing] = useState(false);

  return (
    <>
      <SheetHeader className="shrink-0 border-b px-5 py-4 text-left sm:px-6">
        <SheetTitle>{isEditing ? "Edit transaction" : "Transaction details"}</SheetTitle>
        <SheetDescription>
          {isEditing
            ? "Human-facing details are separate from accounting entries."
            : "One human record with every balance-affecting entry shown below."}
        </SheetDescription>
      </SheetHeader>
      {isEditing ? (
        <TransactionDetailsForm
          transaction={transaction}
          onCancel={() => setIsEditing(false)}
          onSaved={onClose}
        />
      ) : (
        <TransactionOverview
          transaction={transaction}
          accounts={accounts}
          unitsByCode={unitsByCode}
          appTimezone={appTimezone}
          onEdit={() => setIsEditing(true)}
        />
      )}
    </>
  );
}

export function TransactionDetailsDialog({
  transaction,
  accounts,
  unitsByCode,
  appTimezone,
  onOpenChange,
}: TransactionDetailsDialogProps) {
  return (
    <Sheet open={transaction !== null} onOpenChange={onOpenChange}>
      <SheetContent side="right" className="flex h-full w-full flex-col p-0 sm:max-w-xl">
        {transaction && (
          <TransactionDetailsContent
            key={transaction.id}
            transaction={transaction}
            accounts={accounts}
            unitsByCode={unitsByCode}
            appTimezone={appTimezone}
            onClose={() => onOpenChange(false)}
          />
        )}
      </SheetContent>
    </Sheet>
  );
}
