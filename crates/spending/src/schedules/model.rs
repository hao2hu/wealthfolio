use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::records::SpendingRecordActivityRole;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleFrequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl ScheduleFrequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "daily" => Some(Self::Daily),
            "weekly" => Some(Self::Weekly),
            "monthly" => Some(Self::Monthly),
            "yearly" => Some(Self::Yearly),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendingScheduleStatus {
    Active,
    Paused,
    Ended,
}

impl SpendingScheduleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Ended => "ended",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Active),
            "paused" => Some(Self::Paused),
            "ended" => Some(Self::Ended),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleOccurrenceStatus {
    Upcoming,
    Generated,
    Skipped,
    Overridden,
}

impl ScheduleOccurrenceStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Upcoming => "upcoming",
            Self::Generated => "generated",
            Self::Skipped => "skipped",
            Self::Overridden => "overridden",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "upcoming" => Some(Self::Upcoming),
            "generated" => Some(Self::Generated),
            "skipped" => Some(Self::Skipped),
            "overridden" => Some(Self::Overridden),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleCategoryAssignment {
    pub taxonomy_id: String,
    pub category_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleActivityTemplate {
    pub account_id: String,
    pub activity_type: String,
    pub subtype: Option<String>,
    #[serde(with = "exact_decimal_string")]
    pub amount: Decimal,
    pub currency: String,
    pub notes: Option<String>,
    pub role: SpendingRecordActivityRole,
    #[serde(default)]
    pub category_assignments: Vec<ScheduleCategoryAssignment>,
}

mod exact_decimal_string {
    use std::str::FromStr;

    use rust_decimal::Decimal;
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(value: &Decimal, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&value.to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Decimal, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum DecimalInput {
            Decimal(Decimal),
            String(String),
        }

        match DecimalInput::deserialize(deserializer)? {
            DecimalInput::Decimal(value) => Ok(value),
            DecimalInput::String(value) => Decimal::from_str(value.trim())
                .map_err(|_| D::Error::custom("amount must be an exact decimal string or number")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingScheduleTemplate {
    pub title: Option<String>,
    pub memo: Option<String>,
    pub activities: Vec<ScheduleActivityTemplate>,
    #[serde(default)]
    pub label_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingSchedule {
    pub id: String,
    pub name: String,
    pub timezone: String,
    pub frequency: ScheduleFrequency,
    pub interval: u32,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub next_occurrence: NaiveDate,
    pub status: SpendingScheduleStatus,
    pub template_version: u32,
    pub template: SpendingScheduleTemplate,
    pub predecessor_id: Option<String>,
    pub source_system: Option<String>,
    pub source_record_id: Option<String>,
    pub needs_review: bool,
    pub review_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSpendingSchedule {
    pub id: Option<String>,
    pub name: String,
    pub timezone: String,
    pub frequency: ScheduleFrequency,
    pub interval: u32,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub template: SpendingScheduleTemplate,
    pub predecessor_id: Option<String>,
    pub source_system: Option<String>,
    pub source_record_id: Option<String>,
    #[serde(default)]
    pub needs_review: bool,
    pub review_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingScheduleOccurrence {
    pub id: String,
    pub schedule_id: String,
    pub scheduled_for: NaiveDate,
    pub spending_record_id: Option<String>,
    pub status: ScheduleOccurrenceStatus,
    pub template_version: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn template(amount: Decimal) -> ScheduleActivityTemplate {
        ScheduleActivityTemplate {
            account_id: "cash".to_string(),
            activity_type: "WITHDRAWAL".to_string(),
            subtype: None,
            amount,
            currency: "POINT".to_string(),
            notes: None,
            role: SpendingRecordActivityRole::Payment,
            category_assignments: Vec::new(),
        }
    }

    #[test]
    fn activity_amount_serializes_as_an_exact_decimal_string() {
        let value = serde_json::to_value(template("123.45678901".parse().unwrap())).unwrap();
        assert_eq!(value["amount"], "123.45678901");
    }

    #[test]
    fn activity_amount_accepts_string_and_numeric_inputs() {
        let base = json!({
            "accountId": "cash",
            "activityType": "WITHDRAWAL",
            "subtype": null,
            "currency": "CAD",
            "notes": null,
            "role": "payment",
            "categoryAssignments": []
        });
        for amount in [json!("1250.25"), json!(1250.25)] {
            let mut value = base.clone();
            value["amount"] = amount;
            let parsed: ScheduleActivityTemplate = serde_json::from_value(value).unwrap();
            assert_eq!(parsed.amount, Decimal::new(125025, 2));
        }
    }
}
