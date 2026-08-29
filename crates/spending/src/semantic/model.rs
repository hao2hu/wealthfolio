use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpendingMetric {
    GrossSpending,
    Refunds,
    NetSpending,
    Income,
    SavingTransfers,
    InternalTransfers,
    Fees,
    TransactionCount,
    ActivityCount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpendingDimension {
    Day,
    Week,
    Month,
    Year,
    Account,
    AccountType,
    Merchant,
    Category,
    Label,
    Schedule,
    NativeUnit,
    Status,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingQueryPeriod {
    pub from: NaiveDate,
    pub to: NaiveDate,
    #[serde(default = "default_date_basis")]
    pub date_basis: String,
}

fn default_date_basis() -> String {
    "occurred".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingQueryFilters {
    #[serde(default)]
    pub account_ids: Vec<String>,
    #[serde(default)]
    pub category_ids: Vec<String>,
    #[serde(default)]
    pub label_ids: Vec<String>,
    #[serde(default)]
    pub merchant_ids: Vec<String>,
    #[serde(default)]
    pub schedule_ids: Vec<String>,
    #[serde(default)]
    pub statuses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingQueryRequest {
    pub period: SpendingQueryPeriod,
    #[serde(default)]
    pub filters: SpendingQueryFilters,
    #[serde(default = "default_metrics")]
    pub metrics: Vec<SpendingMetric>,
    #[serde(default)]
    pub group_by: Vec<SpendingDimension>,
    pub reporting_unit: String,
    #[serde(default = "default_timezone")]
    pub timezone: String,
}

fn default_metrics() -> Vec<SpendingMetric> {
    vec![
        SpendingMetric::NetSpending,
        SpendingMetric::TransactionCount,
    ]
}

fn default_timezone() -> String {
    "UTC".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingMetricValues {
    pub gross_spending: Decimal,
    pub refunds: Decimal,
    pub net_spending: Decimal,
    pub income: Decimal,
    pub saving_transfers: Decimal,
    pub internal_transfers: Decimal,
    pub fees: Decimal,
    pub transaction_count: usize,
    pub activity_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingQueryGroup {
    pub key: String,
    pub label: String,
    pub additive: bool,
    pub values: SpendingMetricValues,
    pub record_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingConversionCoverage {
    pub reporting_unit: String,
    pub included_activity_count: usize,
    pub excluded_activity_count: usize,
    pub coverage_ratio: f64,
    pub missing_conversions: Vec<String>,
    pub native_excluded_totals: BTreeMap<String, Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingQueryResponse {
    pub semantic_version: String,
    pub applied_period: SpendingQueryPeriod,
    pub applied_filters: SpendingQueryFilters,
    pub timezone: String,
    pub reporting_unit: String,
    pub fx_as_of_policy: String,
    pub selected_metrics: Vec<SpendingMetric>,
    pub group_by: Vec<SpendingDimension>,
    pub overall: SpendingMetricValues,
    pub record_ids: Vec<String>,
    pub groups: Vec<SpendingQueryGroup>,
    pub coverage: SpendingConversionCoverage,
    pub uncategorized_activity_count: usize,
    pub unreviewed_record_count: usize,
    pub data_as_of: DateTime<Utc>,
}
