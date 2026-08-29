use anyhow::Result;
use async_trait::async_trait;

use super::model::{
    NewSpendingRecord, SpendingMerchant, SpendingMerchantAlias, SpendingRecordDetail,
    SpendingRecordLink, SpendingRecordLinkType, SpendingRecordMetadataSource, UpdateSpendingRecord,
};

#[async_trait]
pub trait SpendingRecordRepositoryTrait: Send + Sync {
    async fn get(&self, id: &str) -> Result<Option<SpendingRecordDetail>>;
    async fn list_for_activity_ids(
        &self,
        activity_ids: &[String],
    ) -> Result<Vec<SpendingRecordDetail>>;
    async fn create(&self, record: NewSpendingRecord) -> Result<SpendingRecordDetail>;
    async fn update(
        &self,
        id: String,
        update: UpdateSpendingRecord,
    ) -> Result<SpendingRecordDetail>;
    async fn backfill_unassigned(&self) -> Result<usize>;
    async fn list_merchants(&self) -> Result<Vec<SpendingMerchant>>;
    async fn create_merchant(
        &self,
        canonical_name: String,
        default_category_id: Option<String>,
    ) -> Result<SpendingMerchant>;
    async fn add_merchant_alias(
        &self,
        merchant_id: String,
        normalized_alias: String,
        source: SpendingRecordMetadataSource,
    ) -> Result<SpendingMerchantAlias>;
    async fn set_merchant(
        &self,
        record_id: String,
        merchant_id: Option<String>,
    ) -> Result<SpendingRecordDetail>;
    async fn create_link(
        &self,
        from_record_id: String,
        to_record_id: String,
        relationship_type: SpendingRecordLinkType,
        source: SpendingRecordMetadataSource,
    ) -> Result<SpendingRecordLink>;
    async fn delete_link(&self, id: &str) -> Result<()>;
    async fn list_links(&self, record_id: &str) -> Result<Vec<SpendingRecordLink>>;
}
