import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Input,
  Label,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Textarea,
} from "@wealthfolio/ui";
import { useState } from "react";
import { toast } from "sonner";

import { QueryKeys } from "@/lib/query-keys";

import {
  createSpendingMerchant,
  listSpendingMerchants,
  setSpendingRecordMerchant,
  updateSpendingRecord,
} from "../adapters/spending-records";
import type { SpendingTransactionSummary } from "../types/cash-activity";

interface TransactionDetailsDialogProps {
  transaction: SpendingTransactionSummary | null;
  onOpenChange: (open: boolean) => void;
}

const NO_MERCHANT = "__none__";
const NEW_MERCHANT = "__new__";

function TransactionDetailsForm({
  transaction,
  onClose,
}: {
  transaction: SpendingTransactionSummary;
  onClose: () => void;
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
      onClose();
    },
    onError: () => toast.error("Failed to update transaction details."),
  });

  return (
    <>
      <DialogHeader>
        <DialogTitle>Edit transaction details</DialogTitle>
        <DialogDescription>
          Name and notes describe the human-facing transaction. Amounts and accounts remain in its
          accounting entries.
        </DialogDescription>
      </DialogHeader>
      <div className="space-y-4 py-2">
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
            rows={3}
          />
        </div>
        {transaction.originalDescription && (
          <div className="space-y-1.5">
            <Label>Original imported description</Label>
            <p className="bg-muted/50 text-muted-foreground max-h-24 overflow-auto rounded-md border px-3 py-2 text-xs">
              {transaction.originalDescription}
            </p>
          </div>
        )}
      </div>
      <DialogFooter>
        <Button variant="outline" onClick={onClose} disabled={mutation.isPending}>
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
      </DialogFooter>
    </>
  );
}

export function TransactionDetailsDialog({
  transaction,
  onOpenChange,
}: TransactionDetailsDialogProps) {
  return (
    <Dialog open={transaction !== null} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        {transaction && (
          <TransactionDetailsForm
            key={transaction.id}
            transaction={transaction}
            onClose={() => onOpenChange(false)}
          />
        )}
      </DialogContent>
    </Dialog>
  );
}
