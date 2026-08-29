use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use chrono::NaiveDate;

use super::{
    NewSpendingLabel, SpendingActivityLabel, SpendingLabel, SpendingLabelAssignmentSource,
    SpendingLabelRepositoryTrait, SpendingLabelReviewState,
};
use crate::error::SpendingError;

pub struct SpendingLabelService {
    repository: Arc<dyn SpendingLabelRepositoryTrait>,
}

impl SpendingLabelService {
    pub fn new(repository: Arc<dyn SpendingLabelRepositoryTrait>) -> Self {
        Self { repository }
    }

    pub async fn list(&self, include_archived: bool) -> Result<Vec<SpendingLabel>> {
        self.repository.list(include_archived).await
    }

    pub async fn create(&self, mut label: NewSpendingLabel) -> Result<SpendingLabel> {
        label.name = label.name.trim().to_string();
        if label.name.is_empty() {
            return Err(invalid("label name cannot be blank"));
        }
        validate_bounds(label.starts_on.as_deref(), label.ends_on.as_deref())?;
        self.repository.create(label).await
    }

    pub async fn list_for_activities(
        &self,
        activity_ids: &[String],
    ) -> Result<HashMap<String, Vec<SpendingLabel>>> {
        self.repository.list_for_activities(activity_ids).await
    }

    pub async fn assign(
        &self,
        activity_id: String,
        label_id: String,
        source: SpendingLabelAssignmentSource,
        confidence: Option<f64>,
        review_state: SpendingLabelReviewState,
    ) -> Result<SpendingActivityLabel> {
        if confidence.is_some_and(|value| !(0.0..=1.0).contains(&value)) {
            return Err(invalid("label confidence must be between 0 and 1"));
        }
        self.repository
            .assign(activity_id, label_id, source, confidence, review_state)
            .await
    }

    pub async fn unassign(&self, activity_id: &str, label_id: &str) -> Result<()> {
        self.repository.unassign(activity_id, label_id).await
    }
}

fn validate_bounds(starts_on: Option<&str>, ends_on: Option<&str>) -> Result<()> {
    match (starts_on, ends_on) {
        (None, None) => Ok(()),
        (Some(start), Some(end)) => {
            let start = NaiveDate::parse_from_str(start, "%Y-%m-%d")
                .map_err(|_| invalid("label start date must use YYYY-MM-DD"))?;
            let end = NaiveDate::parse_from_str(end, "%Y-%m-%d")
                .map_err(|_| invalid("label end date must use YYYY-MM-DD"))?;
            if start > end {
                Err(invalid("label start date must not be after end date"))
            } else {
                Ok(())
            }
        }
        _ => Err(invalid("label dates must provide both start and end")),
    }
}

fn invalid(message: &str) -> anyhow::Error {
    SpendingError::InvalidInput {
        message: message.to_string(),
    }
    .into()
}
