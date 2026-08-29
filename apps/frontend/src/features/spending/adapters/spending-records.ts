import { invoke, logger } from "#platform";

import type {
  NewSpendingRecord,
  SpendingMerchant,
  SpendingMerchantAlias,
  SpendingRecordDetail,
  SpendingRecordLink,
  SpendingRecordLinkType,
  SpendingRecordMetadataSource,
  UpdateSpendingRecord,
} from "../types/spending-record";

export async function getSpendingRecord(id: string): Promise<SpendingRecordDetail | null> {
  try {
    return await invoke<SpendingRecordDetail | null>("get_spending_record", { id });
  } catch (error) {
    logger.error("Error fetching spending record.");
    throw error;
  }
}

export async function createSpendingRecord(
  record: NewSpendingRecord,
): Promise<SpendingRecordDetail> {
  return invoke<SpendingRecordDetail>("create_spending_record", { record });
}

export async function updateSpendingRecord(
  id: string,
  update: UpdateSpendingRecord,
): Promise<SpendingRecordDetail> {
  return invoke<SpendingRecordDetail>("update_spending_record", { id, update });
}

export async function createSpendingMerchant(
  canonicalName: string,
  defaultCategoryId?: string | null,
): Promise<SpendingMerchant> {
  return invoke<SpendingMerchant>("create_spending_merchant", {
    canonicalName,
    defaultCategoryId,
  });
}

export async function listSpendingMerchants(): Promise<SpendingMerchant[]> {
  return invoke<SpendingMerchant[]>("list_spending_merchants");
}

export async function addSpendingMerchantAlias(
  merchantId: string,
  alias: string,
  source: SpendingRecordMetadataSource,
): Promise<SpendingMerchantAlias> {
  return invoke<SpendingMerchantAlias>("add_spending_merchant_alias", {
    merchantId,
    alias,
    source,
  });
}

export async function setSpendingRecordMerchant(
  recordId: string,
  merchantId: string | null,
): Promise<SpendingRecordDetail> {
  return invoke<SpendingRecordDetail>("set_spending_record_merchant", {
    recordId,
    merchantId,
  });
}

export async function listSpendingRecordLinks(recordId: string): Promise<SpendingRecordLink[]> {
  return invoke<SpendingRecordLink[]>("list_spending_record_links", { recordId });
}

export async function createSpendingRecordLink(
  fromRecordId: string,
  toRecordId: string,
  relationshipType: SpendingRecordLinkType,
  source: SpendingRecordMetadataSource,
): Promise<SpendingRecordLink> {
  return invoke<SpendingRecordLink>("create_spending_record_link", {
    fromRecordId,
    toRecordId,
    relationshipType,
    source,
  });
}

export async function deleteSpendingRecordLink(id: string): Promise<void> {
  return invoke<void>("delete_spending_record_link", { id });
}
