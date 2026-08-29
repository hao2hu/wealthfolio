use std::collections::HashMap;

use anyhow::Result;
use async_trait::async_trait;

use super::{
    NewSpendingLabel, SpendingActivityLabel, SpendingLabel, SpendingLabelAssignmentSource,
    SpendingLabelReviewState,
};

#[async_trait]
pub trait SpendingLabelRepositoryTrait: Send + Sync {
    async fn list(&self, include_archived: bool) -> Result<Vec<SpendingLabel>>;
    async fn create(&self, label: NewSpendingLabel) -> Result<SpendingLabel>;
    async fn list_for_activities(
        &self,
        activity_ids: &[String],
    ) -> Result<HashMap<String, Vec<SpendingLabel>>>;
    async fn assign(
        &self,
        activity_id: String,
        label_id: String,
        source: SpendingLabelAssignmentSource,
        confidence: Option<f64>,
        review_state: SpendingLabelReviewState,
    ) -> Result<SpendingActivityLabel>;
    async fn unassign(&self, activity_id: &str, label_id: &str) -> Result<()>;
}
