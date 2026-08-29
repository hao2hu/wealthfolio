use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendingRecordReviewState {
    Confirmed,
    NeedsReview,
}

impl SpendingRecordReviewState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::NeedsReview => "needs_review",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "confirmed" => Some(Self::Confirmed),
            "needs_review" => Some(Self::NeedsReview),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendingRecordActivityRole {
    Payment,
    Receipt,
    Fee,
    Tax,
    Discount,
    Reward,
    Receivable,
    Payable,
    TransferOut,
    TransferIn,
}

impl SpendingRecordActivityRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Payment => "payment",
            Self::Receipt => "receipt",
            Self::Fee => "fee",
            Self::Tax => "tax",
            Self::Discount => "discount",
            Self::Reward => "reward",
            Self::Receivable => "receivable",
            Self::Payable => "payable",
            Self::TransferOut => "transfer_out",
            Self::TransferIn => "transfer_in",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "payment" => Some(Self::Payment),
            "receipt" => Some(Self::Receipt),
            "fee" => Some(Self::Fee),
            "tax" => Some(Self::Tax),
            "discount" => Some(Self::Discount),
            "reward" => Some(Self::Reward),
            "receivable" => Some(Self::Receivable),
            "payable" => Some(Self::Payable),
            "transfer_out" => Some(Self::TransferOut),
            "transfer_in" => Some(Self::TransferIn),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingRecord {
    pub id: String,
    pub title: Option<String>,
    pub original_description: Option<String>,
    pub memo: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub source_system: Option<String>,
    pub source_scope: Option<String>,
    pub source_record_id: Option<String>,
    pub import_run_id: Option<String>,
    pub review_state: SpendingRecordReviewState,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub merchant_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingRecordActivity {
    pub activity_id: String,
    pub record_id: String,
    pub role: SpendingRecordActivityRole,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingRecordDetail {
    pub record: SpendingRecord,
    pub activities: Vec<SpendingRecordActivity>,
    pub merchant: Option<SpendingMerchant>,
}

/// Record context attached to a child Activity in spending read models.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingRecordContext {
    pub id: String,
    pub title: Option<String>,
    pub original_description: Option<String>,
    pub memo: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub review_state: SpendingRecordReviewState,
    pub activity_role: SpendingRecordActivityRole,
    pub activity_count: usize,
    pub merchant_id: Option<String>,
    pub merchant_name: Option<String>,
    pub source_system: Option<String>,
    pub source_scope: Option<String>,
    pub source_record_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendingRecordLinkType {
    RefundOf,
    ReimbursementOf,
    RepaymentOf,
    AdjustmentOf,
}

impl SpendingRecordLinkType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RefundOf => "refund_of",
            Self::ReimbursementOf => "reimbursement_of",
            Self::RepaymentOf => "repayment_of",
            Self::AdjustmentOf => "adjustment_of",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "refund_of" => Some(Self::RefundOf),
            "reimbursement_of" => Some(Self::ReimbursementOf),
            "repayment_of" => Some(Self::RepaymentOf),
            "adjustment_of" => Some(Self::AdjustmentOf),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendingRecordMetadataSource {
    Manual,
    Import,
    Rule,
    Ai,
}

impl SpendingRecordMetadataSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Import => "import",
            Self::Rule => "rule",
            Self::Ai => "ai",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "manual" => Some(Self::Manual),
            "import" => Some(Self::Import),
            "rule" => Some(Self::Rule),
            "ai" => Some(Self::Ai),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingMerchant {
    pub id: String,
    pub canonical_name: String,
    pub default_category_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingMerchantAlias {
    pub id: String,
    pub normalized_alias: String,
    pub source: SpendingRecordMetadataSource,
    pub merchant_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingRecordLink {
    pub id: String,
    pub from_record_id: String,
    pub to_record_id: String,
    pub relationship_type: SpendingRecordLinkType,
    pub source: SpendingRecordMetadataSource,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSpendingRecordActivity {
    pub activity_id: String,
    pub role: SpendingRecordActivityRole,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSpendingRecord {
    pub id: Option<String>,
    pub title: Option<String>,
    pub original_description: Option<String>,
    pub memo: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub source_system: Option<String>,
    pub source_scope: Option<String>,
    pub source_record_id: Option<String>,
    pub import_run_id: Option<String>,
    pub review_state: SpendingRecordReviewState,
    pub merchant_id: Option<String>,
    pub activities: Vec<NewSpendingRecordActivity>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSpendingRecord {
    #[serde(default, deserialize_with = "deserialize_optional_string")]
    pub title: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_optional_string")]
    pub memo: Option<Option<String>>,
    pub occurred_at: Option<DateTime<Utc>>,
    pub review_state: Option<SpendingRecordReviewState>,
}

fn deserialize_optional_string<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod update_tests {
    use super::*;

    #[test]
    fn update_record_distinguishes_omitted_and_cleared_text() {
        let omitted: UpdateSpendingRecord = serde_json::from_value(serde_json::json!({})).unwrap();
        let cleared: UpdateSpendingRecord =
            serde_json::from_value(serde_json::json!({ "title": null, "memo": null })).unwrap();

        assert_eq!(omitted.title, None);
        assert_eq!(omitted.memo, None);
        assert_eq!(cleared.title, Some(None));
        assert_eq!(cleared.memo, Some(None));
    }
}
