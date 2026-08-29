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
  TableCell,
  TableRow,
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

interface TransactionRowProps {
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

function TransactionRowImpl({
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
}: TransactionRowProps) {
  const dateFormatting = useDateFormatting();

  const { t } = useTranslation();
  const a = row.activity;
  const { isOutflow, isIncome, isSaving, isRefund, isNeutral } = getTransactionDisplay(
    a,
    account?.accountType,
  );
  const accountName =
    [...new Set(recordAccounts.map((item) => item.name))].join(" ↔ ") ||
    account?.name ||
    a.accountId;
  const currencyLabel = [...new Set(row.activities.map((item) => item.currency))].join(" / ");
  const rowAriaLabel = isSelected
    ? t("spending:transactions.deselect")
    : t("spending:transactions.select");
  const activityType = getEffectiveCashActivityType(a);
  const isTransfer = isTransferCashActivity(a);
  const transferLinkStatus = getTransferLinkStatus(a);
  const record = a.spendingRecord;
  const { merchant, name, notes, notesAreOriginalDescription } = getTransactionTextDisplay(
    row.transaction,
  );
  const canMarkReimbursement =
    isIncome && !isCreditCardAccountType(account?.accountType) && activityType !== "CREDIT";
  const formattedDate = formatDateTime(a.activityDate, dateFormatting, appTimezone);
  const typeBadgeVariant =
    isIncome || isSaving || isRefund ? "success" : isOutflow ? "destructive" : "secondary";

  return (
    <TableRow
      data-state={isSelected ? "selected" : undefined}
      className={cn(row.needsReview && "bg-amber-500/5")}
    >
      <TableCell>
        <Checkbox
          checked={isSelected}
          onCheckedChange={() => onToggleSelect(a.id)}
          aria-label={rowAriaLabel}
        />
      </TableCell>
      <TableCell className="hidden whitespace-nowrap text-sm sm:table-cell">
        <div className="ml-2 flex flex-col">
          <span>{formattedDate.date}</span>
          <span className="text-muted-foreground text-xs font-light">{formattedDate.time}</span>
        </div>
      </TableCell>
      <TableCell className="hidden md:table-cell">
        <Badge variant={typeBadgeVariant} className="rounded-sm text-xs font-normal">
          {getCashActivityLabel(activityType, account?.accountType, a.subtype)}
        </Badge>
      </TableCell>
      <TableCell className="hidden text-sm xl:table-cell">
        <div className="truncate">{accountName}</div>
        <div className="text-muted-foreground text-[10px]">{currencyLabel}</div>
      </TableCell>
      <TableCell className="hidden max-w-[180px] text-sm lg:table-cell">
        <button
          type="button"
          onClick={() => onEditDetails(row)}
          className="block w-full truncate text-left font-medium hover:underline"
          aria-label={`View transaction${merchant ? ` from ${merchant}` : ""}`}
        >
          {merchant ?? <span className="text-muted-foreground font-normal italic">—</span>}
        </button>
      </TableCell>
      <TableCell className="text-foreground max-w-[220px] text-sm">
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => onEditDetails(row)}
            className="min-w-0 truncate text-left hover:underline"
            aria-label={`View transaction${name ? ` named ${name}` : ""}`}
          >
            {name ?? <span className="text-muted-foreground italic">—</span>}
          </button>
          {record && record.activityCount > 1 && (
            <Badge variant="secondary" className="shrink-0 text-[10px]">
              {t("common:globalEvents.activities", { count: record.activityCount })}
            </Badge>
          )}
          {row.needsReview && (
            <Badge variant="outline" className="border-amber-500/50 text-[10px] text-amber-600">
              {t("spending:transactions.review")}
            </Badge>
          )}
        </div>
        <div className="text-muted-foreground mt-0.5 truncate text-[11px] sm:hidden">
          {formattedDate.date} {formattedDate.time} · {accountName}
        </div>
      </TableCell>
      <TableCell className="hidden max-w-[280px] text-sm xl:table-cell">
        <span
          className={cn("block truncate", !notes && "text-muted-foreground italic")}
          title={notesAreOriginalDescription ? t("spending:txTab.rawDescription") : undefined}
        >
          {notes ?? "—"}
        </span>
      </TableCell>
      <TableCell className="hidden md:table-cell">
        {isNeutral ? (
          <span className="text-muted-foreground text-xs">
            {t("spending:transactions.neutral")}
          </span>
        ) : row.splitCount > 0 ? (
          <button
            type="button"
            className="hover:bg-muted/60 -mx-1 inline-flex max-w-[180px] items-center gap-1.5 rounded-md px-1.5 py-0.5 text-left transition-colors"
            onClick={() => onEditSplits(row)}
          >
            <Icons.SplitHorizontal className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
            <span className="truncate text-sm">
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
                className="hover:bg-muted/60 -mx-1 inline-flex max-w-[180px] items-center gap-1.5 rounded-md px-1.5 py-0.5 text-left transition-colors"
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
                    <span className="truncate text-sm">{row.category.name}</span>
                  </>
                ) : (
                  <span className="text-muted-foreground inline-flex items-center gap-1 text-xs italic">
                    <Icons.Plus className="h-3 w-3" aria-hidden="true" />
                    {t("spending:transactions.categorize")}
                  </span>
                )}
              </button>
            }
          />
        )}
      </TableCell>
      <TableCell className="hidden text-sm lg:table-cell">
        <QuickLabelPopover
          labels={labels}
          selectedLabelIds={selectedLabelIds}
          partialLabelIds={partialLabelIds}
          onToggle={onToggleLabel}
          onCreate={onCreateLabel}
          trigger={
            <button
              type="button"
              aria-label="Edit labels"
              className="hover:bg-muted/60 -mx-1 inline-flex max-w-[180px] items-center gap-1.5 rounded-md px-1.5 py-0.5 text-left transition-colors"
            >
              {selectedLabelIds.size + partialLabelIds.size > 0 ? (
                <span className="flex min-w-0 items-center gap-1">
                  {labels
                    .filter(
                      (label) => selectedLabelIds.has(label.id) || partialLabelIds.has(label.id),
                    )
                    .slice(0, 2)
                    .map((label) => (
                      <Badge key={label.id} variant="secondary" className="max-w-[90px] truncate">
                        {label.name}
                      </Badge>
                    ))}
                </span>
              ) : (
                <span className="text-muted-foreground inline-flex items-center gap-1 text-xs italic">
                  <Icons.Plus className="h-3 w-3" aria-hidden="true" />
                  Labels
                </span>
              )}
            </button>
          }
        />
      </TableCell>
      <TableCell className="text-right text-sm font-medium tabular-nums">
        <TransactionNativeAmounts
          activities={row.activities}
          accounts={recordAccounts.length > 0 ? recordAccounts : account ? [account] : []}
          unitsByCode={unitsByCode}
        />
      </TableCell>
      <TableCell>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              variant="ghost"
              size="icon"
              className="h-8 w-8"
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
      </TableCell>
    </TableRow>
  );
}

export const TransactionRow = memo(TransactionRowImpl);
