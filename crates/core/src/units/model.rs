use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitKind {
    Fiat,
    CustomCurrency,
    Reward,
}

impl UnitKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fiat => "fiat",
            Self::CustomCurrency => "custom_currency",
            Self::Reward => "reward",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub code: String,
    pub name: String,
    pub symbol: Option<String>,
    pub kind: UnitKind,
    pub decimal_places: u8,
    pub valuation_unit_code: Option<String>,
    pub include_in_net_worth: bool,
    pub needs_review: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewUnit {
    pub code: String,
    pub name: String,
    pub symbol: Option<String>,
    pub kind: UnitKind,
    pub decimal_places: u8,
    pub valuation_unit_code: Option<String>,
    pub include_in_net_worth: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitValuationSource {
    Market,
    Manual,
    Import,
}

impl UnitValuationSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Market => "market",
            Self::Manual => "manual",
            Self::Import => "import",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitValuation {
    pub id: String,
    pub from_unit_code: String,
    pub to_unit_code: String,
    pub rate: Decimal,
    pub effective_at: DateTime<Utc>,
    pub source: UnitValuationSource,
    pub source_record_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewUnitValuation {
    pub id: Option<String>,
    pub from_unit_code: String,
    pub to_unit_code: String,
    pub rate: Decimal,
    pub effective_at: DateTime<Utc>,
    pub source: UnitValuationSource,
    pub source_record_id: Option<String>,
}
