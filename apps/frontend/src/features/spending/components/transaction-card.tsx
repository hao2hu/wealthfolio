import { memo } from "react";
import { useTranslation } from "react-i18next";

import type { Account } from "@/lib/types";
import { cn, formatDateTime } from "@/lib/utils";
import {
  Badge,
  Button,
  Checkbox,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  Icons,
  useDateFormatting,
} from "@wealthfolio/ui";

import {
  getCashActivityLabel,
  getEffectiveCashActivityType,
  isCreditCardAccountType,
} from "../lib/constants";
import {
  getTransactionDisplay,
  getTransactionTextDisplay,
  getTransferLinkStatus,
  isTransferCashActivity,
  type TransactionRowVM,
} from "../lib/transactions-helpers";
import { QuickCategorizePopover } from "./quick-categorize-popover";
import { QuickLabelPopover } from "./quick-label-popover";
import { TransactionNativeAmounts } from "./spending-amount";
import type { SpendingLabel } from "../types/label";
import type { SpendingUnit } from "../types/unit";

interface TransactionCardProps {
  row: TransactionRowVM;
  account: Account | undefined;
  recordAccounts: Account[];
  labels: SpendingLabel[];
  unitsByCode: ReadonlyMap<string, SpendingUnit>;
  selectedLabelIds: Set<string>;
  partialLabelIds: Set<string>;
  appTimezone?: string;
  isSelected: boolean;
  onToggleSelect: (id: string) => void;
  onAssignCategory: (activityId: string, taxonomyId: string, categoryId: string) => void;
  onClearCategory: (activityId: string, taxonomyId: string) => void;
  onToggleLabel: (labelId: string, remove: boolean) => Promise<void> | void;
  onCreateLabel: (name: string) => Promise<void> | void;
  onMarkReimbursement: (row: TransactionRowVM) => void;
  onEditSplits: (row: TransactionRowVM) => void;
  onEditDetails: (row: TransactionRowVM) => void;
  onEdit: (row: TransactionRowVM) => void;
  onDuplicate: (row: TransactionRowVM) => void;
  onDelete: (row: TransactionRowVM) => void;
  onLinkTransfer?: (row: TransactionRowVM) => void;
  onUnlinkTransfer?: (row: TransactionRowVM) => void;
}

const CHIP =
  "border-border/60 bg-background/50 hover:bg-muted/60 inline-flex max-w-full items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs transition-colors";

function TransactionCardImpl({
  row,
  account,
  recordAccounts,
  labels,
  unitsByCode,
  selectedLabelIds,
  partialLabelIds,
  appTimezone,
  isSelected,
  onToggleSelect,
  onAssignCategory,
  onClearCategory,
  onToggleLabel,
  onCreateLabel,
  onMarkReimbursement,
  onEditSplits,
  onEditDetails,
  onEdit,
  onDuplicate,
  onDelete,
  onLinkTransfer,
  onUnlinkTransfer,
}: TransactionCardProps) {
  const dateFormatting = useDateFormatting();

  const { t } = useTranslation();
  const a = row.activity;
  const { isIncome, isSaving, isNeutral } = getTransactionDisplay(a, account?.accountType);
  const accountName =
    [...new Set(recordAccounts.map((item) => item.name))].join(" ↔ ") ||
    account?.name ||
    a.accountId;
  const activityType = getEffectiveCashActivityType(a);
  const isTransfer = isTransferCashActivity(a);
  const transferLinkStatus = getTransferLinkStatus(a);
  const record = a.spendingRecord;
  const { merchant, name, notes, notesAreOriginalDescription } = getTransactionTextDisplay(
    row.transaction,
  );
  const primaryText = merchant ?? name ?? notes;
  const canMarkReimbursement =
    isIncome && !isCreditCardAccountType(account?.accountType) && activityType !== "CREDIT";
  const formattedDate = formatDateTime(a.activityDate, dateFormatting, appTimezone);

  return (
    <div
      data-state={isSelected ? "selected" : undefined}
      className={cn(
        "border-border/40 bg-card/40 rounded-2xl border p-3",
        row.needsReview && "border-amber-500/40 bg-amber-500/5",
      )}
    >
      <div className="flex items-start gap-3">
        <Checkbox
          checked={isSelected}
          onCheckedChange={() => onToggleSelect(a.id)}
          aria-label={
            isSelected ? t("spending:transactions.deselect") : t("spending:transactions.select")
          }
          className="mt-0.5 shrink-0"
        />
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => onEditDetails(row)}
              className="text-foreground min-w-0 flex-1 truncate text-left text-sm font-medium hover:underline"
              aria-label={`View transaction${primaryText ? ` ${primaryText}` : ""}`}
            >
              {primaryText ?? <span className="text-muted-foreground italic">—</span>}
            </button>
            {record && record.activityCount > 1 && (
              <Badge variant="secondary" className="shrink-0 text-[10px]">
                {t("common:globalEvents.activities", { count: record.activityCount })}
              </Badge>
            )}
            {row.needsReview && (
              <Badge
                variant="outline"
                className="shrink-0 border-amber-500/50 text-[10px] text-amber-600"
              >
                {t("spending:transactions.review")}
              </Badge>
            )}
          </div>
          <div className="text-muted-foreground mt-0.5 truncate text-[11px]">
            {formattedDate.date} {formattedDate.time} · {accountName} ·{" "}
            {getCashActivityLabel(activityType, account?.accountType, a.subtype)}
          </div>
          {name && name !== primaryText && (
            <div className="text-foreground mt-1 truncate text-xs">
              <span className="text-muted-foreground">{t("common:name")}:</span> {name}
            </div>
          )}
          {notes && notes !== primaryText && (
            <div
              className="text-muted-foreground mt-0.5 line-clamp-2 text-xs"
              title={notesAreOriginalDescription ? t("spending:txTab.rawDescription") : undefined}
            >
              <span>{t("spending:txTab.notes")}:</span> {notes}
            </div>
          )}
        </div>
        <TransactionNativeAmounts
          activities={row.activities}
          accounts={recordAccounts.length > 0 ? recordAccounts : account ? [account] : []}
          unitsByCode={unitsByCode}
          className="shrink-0 text-sm font-medium tabular-nums"
        />
      </div>

      <div className="mt-2.5 flex items-center gap-2 pl-7">
        {isNeutral ? (
          <span className="text-muted-foreground text-xs">
            {t("spending:transactions.neutral")}
          </span>
        ) : row.splitCount > 0 ? (
          <button type="button" className={cn(CHIP, "min-w-0")} onClick={() => onEditSplits(row)}>
            <Icons.SplitHorizontal className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
            <span className="truncate">
              {t("spending:transactions.splitLines", { count: row.splitCount })}
            </span>
          </button>
        ) : (
          <QuickCategorizePopover
            scope={isIncome ? "income" : isSaving ? "saving" : "expense"}
            selectedCategoryId={row.category?.id ?? null}
            onSelect={(taxonomyId, categoryId) => onAssignCategory(a.id, taxonomyId, categoryId)}
            onClear={() => row.category && onClearCategory(a.id, row.category.taxonomyId)}
            trigger={
              <button
                type="button"
                aria-label={
                  row.category
                    ? t("spending:transactions.changeCategory", { name: row.category.name })
                    : t("spending:transactions.assignCategory")
                }
                className={cn(CHIP, "min-w-0")}
              >
                {row.category ? (
                  <>
                    {row.category.color && (
                      <span
                        className="h-2.5 w-2.5 shrink-0 rounded-full"
                        style={{ backgroundColor: row.category.color }}
                        aria-hidden="true"
                      />
                    )}
                    <span className="truncate">{row.category.name}</span>
                  </>
                ) : (
                  <span className="text-muted-foreground inline-flex items-center gap-1 italic">
                    <Icons.Plus className="h-3 w-3" aria-hidden="true" />
                    {t("spending:transactions.categorize")}
                  </span>
                )}
              </button>
            }
          />
        )}

        <QuickLabelPopover
          labels={labels}
          selectedLabelIds={selectedLabelIds}
          partialLabelIds={partialLabelIds}
          onToggle={onToggleLabel}
          onCreate={onCreateLabel}
          trigger={
            selectedLabelIds.size + partialLabelIds.size > 0 ? (
              <button type="button" aria-label="Edit labels" className={cn(CHIP, "min-w-0")}>
                <Icons.Tag className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                <span className="truncate">
                  {labels
                    .filter(
                      (label) => selectedLabelIds.has(label.id) || partialLabelIds.has(label.id),
                    )
                    .map((label) => label.name)
                    .join(", ")}
                </span>
              </button>
            ) : (
              <button
                type="button"
                aria-label="Add labels"
                className="border-border/60 bg-background/50 text-muted-foreground hover:bg-muted/60 inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-full border transition-colors"
              >
                <Icons.Tag className="h-3.5 w-3.5" aria-hidden="true" />
              </button>
            )
          }
        />

        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              variant="ghost"
              size="icon"
              className="ml-auto h-8 w-8 shrink-0"
              aria-label={t("spending:transactions.rowActions")}
            >
              <Icons.MoreVertical className="h-4 w-4" aria-hidden="true" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onClick={() => onEditDetails(row)}>
              <Icons.ReceiptText className="mr-2 h-4 w-4" aria-hidden="true" />
              View transaction details
            </DropdownMenuItem>
            <DropdownMenuItem onClick={() => onEdit(row)}>
              <Icons.Pencil className="mr-2 h-4 w-4" aria-hidden="true" />
              Edit accounting entry
            </DropdownMenuItem>
            {canMarkReimbursement && (
              <DropdownMenuItem onClick={() => onMarkReimbursement(row)}>
                <Icons.RefreshCw className="mr-2 h-4 w-4" aria-hidden="true" />
                {t("spending:transactions.markReimbursement")}
              </DropdownMenuItem>
            )}
            {!isNeutral && (
              <DropdownMenuItem onClick={() => onEditSplits(row)}>
                <Icons.SplitHorizontal className="mr-2 h-4 w-4" aria-hidden="true" />
                {t("spending:transactions.splitTransaction")}
              </DropdownMenuItem>
            )}
            <DropdownMenuItem onClick={() => onDuplicate(row)}>
              <Icons.Copy className="mr-2 h-4 w-4" aria-hidden="true" />
              {t("spending:transactions.duplicate")}
            </DropdownMenuItem>
            {isTransfer && (onLinkTransfer || onUnlinkTransfer) ? (
              transferLinkStatus === "linked" ? (
                onUnlinkTransfer ? (
                  <DropdownMenuItem onClick={() => onUnlinkTransfer(row)}>
                    <Icons.Unlink className="mr-2 h-4 w-4" aria-hidden="true" />
                    {t("spending:transactions.unlinkTransfer")}
                  </DropdownMenuItem>
                ) : null
              ) : onLinkTransfer ? (
                <DropdownMenuItem onClick={() => onLinkTransfer(row)}>
                  <Icons.Link className="mr-2 h-4 w-4" aria-hidden="true" />
                  {t("spending:transactions.linkTransfer")}
                </DropdownMenuItem>
              ) : null
            ) : null}
            <DropdownMenuItem className="text-destructive" onClick={() => onDelete(row)}>
              <Icons.Trash className="mr-2 h-4 w-4" aria-hidden="true" />
              {t("common:delete")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>
  );
}

export const TransactionCard = memo(TransactionCardImpl);
