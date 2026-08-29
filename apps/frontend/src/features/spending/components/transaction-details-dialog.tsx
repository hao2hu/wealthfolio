import { useMutation, useQueryClient } from "@tanstack/react-query";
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
  Textarea,
} from "@wealthfolio/ui";
import { useState } from "react";
import { toast } from "sonner";

import { QueryKeys } from "@/lib/query-keys";

import { updateSpendingRecord } from "../adapters/spending-records";
import type { SpendingTransactionSummary } from "../types/cash-activity";

interface TransactionDetailsDialogProps {
  transaction: SpendingTransactionSummary | null;
  onOpenChange: (open: boolean) => void;
}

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
  const mutation = useMutation({
    mutationFn: () =>
      updateSpendingRecord(transaction.id, {
        title: title.trim() || null,
        memo: memo.trim() || null,
      }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: [QueryKeys.SPENDING_TRANSACTIONS] });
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
          <Input
            id="spending-transaction-merchant"
            value={transaction.merchantName ?? ""}
            placeholder="No merchant assigned"
            disabled
          />
          <p className="text-muted-foreground text-xs">
            Merchant directory editing will be added separately so aliases stay consistent.
          </p>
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
        <Button onClick={() => mutation.mutate()} disabled={mutation.isPending}>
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
