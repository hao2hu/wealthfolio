use std::collections::HashSet;
use std::sync::Arc;

use anyhow::Result;

use super::{
    NewSpendingRecord, SpendingMerchant, SpendingMerchantAlias, SpendingRecordDetail,
    SpendingRecordLink, SpendingRecordLinkType, SpendingRecordMetadataSource,
    SpendingRecordRepositoryTrait, UpdateSpendingRecord,
};
use crate::error::SpendingError;

pub struct SpendingRecordService {
    repository: Arc<dyn SpendingRecordRepositoryTrait>,
}

impl SpendingRecordService {
    pub fn new(repository: Arc<dyn SpendingRecordRepositoryTrait>) -> Self {
        Self { repository }
    }

    pub async fn get(&self, id: &str) -> Result<Option<SpendingRecordDetail>> {
        self.repository.get(id).await
    }

    pub async fn list_for_activity_ids(
        &self,
        activity_ids: &[String],
    ) -> Result<Vec<SpendingRecordDetail>> {
        self.repository.list_for_activity_ids(activity_ids).await
    }

    pub async fn create(&self, record: NewSpendingRecord) -> Result<SpendingRecordDetail> {
        validate_new_record(&record)?;
        self.repository.create(record).await
    }

    pub async fn update(
        &self,
        id: String,
        mut update: UpdateSpendingRecord,
    ) -> Result<SpendingRecordDetail> {
        update.title = normalize_text_patch(update.title);
        update.memo = normalize_text_patch(update.memo);
        self.repository.update(id, update).await
    }

    pub async fn backfill_unassigned(&self) -> Result<usize> {
        self.repository.backfill_unassigned().await
    }

    pub async fn list_merchants(&self) -> Result<Vec<SpendingMerchant>> {
        self.repository.list_merchants().await
    }

    pub async fn create_merchant(
        &self,
        canonical_name: String,
        default_category_id: Option<String>,
    ) -> Result<SpendingMerchant> {
        let canonical_name = canonical_name.trim().to_string();
        if canonical_name.is_empty() {
            return Err(SpendingError::InvalidInput {
                message: "merchant name cannot be blank".to_string(),
            }
            .into());
        }
        self.repository
            .create_merchant(canonical_name, default_category_id)
            .await
    }

    pub async fn add_merchant_alias(
        &self,
        merchant_id: String,
        alias: String,
        source: SpendingRecordMetadataSource,
    ) -> Result<SpendingMerchantAlias> {
        let normalized_alias = normalize_merchant_alias(&alias);
        if normalized_alias.is_empty() {
            return Err(SpendingError::InvalidInput {
                message: "merchant alias cannot be blank".to_string(),
            }
            .into());
        }
        self.repository
            .add_merchant_alias(merchant_id, normalized_alias, source)
            .await
    }

    pub async fn set_merchant(
        &self,
        record_id: String,
        merchant_id: Option<String>,
    ) -> Result<SpendingRecordDetail> {
        self.repository.set_merchant(record_id, merchant_id).await
    }

    pub async fn create_link(
        &self,
        from_record_id: String,
        to_record_id: String,
        relationship_type: SpendingRecordLinkType,
        source: SpendingRecordMetadataSource,
    ) -> Result<SpendingRecordLink> {
        if from_record_id == to_record_id {
            return Err(SpendingError::InvalidInput {
                message: "a spending record cannot link to itself".to_string(),
            }
            .into());
        }
        self.repository
            .create_link(from_record_id, to_record_id, relationship_type, source)
            .await
    }

    pub async fn delete_link(&self, id: &str) -> Result<()> {
        self.repository.delete_link(id).await
    }

    pub async fn list_links(&self, record_id: &str) -> Result<Vec<SpendingRecordLink>> {
        self.repository.list_links(record_id).await
    }
}

fn normalize_text_patch(value: Option<Option<String>>) -> Option<Option<String>> {
    value.map(|inner| {
        inner.and_then(|text| {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        })
    })
}

pub fn normalize_merchant_alias(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn validate_new_record(record: &NewSpendingRecord) -> Result<()> {
    if record.activities.is_empty() {
        return Err(SpendingError::InvalidInput {
            message: "a spending record must contain at least one activity".to_string(),
        }
        .into());
    }

    let mut ids = HashSet::with_capacity(record.activities.len());
    if record
        .activities
        .iter()
        .any(|activity| !ids.insert(activity.activity_id.as_str()))
    {
        return Err(SpendingError::InvalidInput {
            message: "a spending record cannot contain the same activity more than once"
                .to_string(),
        }
        .into());
    }

    if record
        .title
        .as_deref()
        .is_some_and(|title| title.trim().is_empty())
    {
        return Err(SpendingError::InvalidInput {
            message: "record title cannot be blank".to_string(),
        }
        .into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{
        NewSpendingRecordActivity, SpendingRecordActivityRole, SpendingRecordReviewState,
    };
    use chrono::Utc;

    fn new_record(activities: Vec<NewSpendingRecordActivity>) -> NewSpendingRecord {
        NewSpendingRecord {
            id: None,
            title: Some("Representative purchase".to_string()),
            original_description: None,
            memo: None,
            occurred_at: Utc::now(),
            source_system: None,
            source_scope: None,
            source_record_id: None,
            import_run_id: None,
            review_state: SpendingRecordReviewState::Confirmed,
            merchant_id: None,
            activities,
        }
    }

    #[test]
    fn rejects_empty_record() {
        let error = validate_new_record(&new_record(Vec::new())).unwrap_err();
        assert!(error.to_string().contains("at least one activity"));
    }

    #[test]
    fn rejects_duplicate_activity_membership() {
        let member = NewSpendingRecordActivity {
            activity_id: "activity-1".to_string(),
            role: SpendingRecordActivityRole::Payment,
            sort_order: None,
        };
        let error = validate_new_record(&new_record(vec![member.clone(), member])).unwrap_err();
        assert!(error.to_string().contains("same activity more than once"));
    }

    #[test]
    fn merchant_alias_normalization_is_stable() {
        assert_eq!(normalize_merchant_alias("  Sample   SHOP  "), "sample shop");
    }
}
