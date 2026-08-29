use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingLabel {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub starts_on: Option<String>,
    pub ends_on: Option<String>,
    pub archived_at: Option<String>,
    pub source_system: Option<String>,
    pub source_record_id: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSpendingLabel {
    pub id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub starts_on: Option<String>,
    pub ends_on: Option<String>,
    pub source_system: Option<String>,
    pub source_record_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendingLabelAssignmentSource {
    Manual,
    Import,
    Rule,
    Ai,
}

impl SpendingLabelAssignmentSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Import => "import",
            Self::Rule => "rule",
            Self::Ai => "ai",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendingLabelReviewState {
    Proposed,
    Confirmed,
    Rejected,
}

impl SpendingLabelReviewState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Confirmed => "confirmed",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingActivityLabel {
    pub id: String,
    pub activity_id: String,
    pub label_id: String,
    pub source: SpendingLabelAssignmentSource,
    pub confidence: Option<f64>,
    pub review_state: SpendingLabelReviewState,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}
