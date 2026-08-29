use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::activity_assignments::ActivityTaxonomyAssignment;
use crate::activity_splits::ActivitySplit;
use crate::records::{SpendingRecordContext, SpendingRecordReviewState};
use wealthfolio_core::activities::Activity;

/// Filter for listing cash activities. All fields optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CashActivityFilter {
    /// Restrict to specific accounts (intersected with the spending account list).
    /// If None, all spending accounts are queried.
    pub account_ids: Option<Vec<String>>,
    /// Restrict to a date window (RFC3339 strings on either side; both inclusive).
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    /// Restrict to specific activity_types. If None, defaults to CASH_ACTIVITY_TYPES.
    pub activity_types: Option<Vec<String>>,
}

/// Status filter for cash-activity search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum CashActivityStatusFilter {
    #[default]
    All,
    NeedsReview,
    Uncategorized,
    Categorized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum CashActivitySortField {
    #[default]
    Date,
    Amount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum SortDirection {
    Asc,
    #[default]
    Desc,
}

/// Search request for cash activities. Powers the spending Transactions page.
/// All filters optional. Server-side: filters → sort → paginate → join assignments.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CashActivitySearchRequest {
    /// Free-text search over notes (payee). Case-insensitive contains-match.
    pub search: Option<String>,
    /// Restrict to these accounts (intersected with the spending account list).
    pub account_ids: Option<Vec<String>>,
    /// Restrict to specific activity_types. If None, defaults to CASH_ACTIVITY_TYPES.
    pub activity_types: Option<Vec<String>>,
    /// Filter to activities assigned to any of these top-level categories
    /// (caller is responsible for expanding subcategories).
    pub category_ids: Option<Vec<String>>,
    /// Filter to activities assigned to specific (sub)category ids.
    pub subcategory_ids: Option<Vec<String>>,
    /// Filter to activities tagged with these events (uses Activity.event_id).
    pub event_ids: Option<Vec<String>>,
    /// Filter to activities explicitly assigned to any of these overlapping labels.
    pub label_ids: Option<Vec<String>>,
    /// Status: All / NeedsReview / Uncategorized / Categorized.
    #[serde(default)]
    pub status: CashActivityStatusFilter,
    /// Date window — RFC3339 strings, inclusive.
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    /// Absolute amount range (operates on |amount|).
    pub min_amount: Option<f64>,
    pub max_amount: Option<f64>,
    /// Sort.
    #[serde(default)]
    pub sort_by: CashActivitySortField,
    #[serde(default)]
    pub sort_dir: SortDirection,
    /// Pagination.
    #[serde(default)]
    pub offset: usize,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    50
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CashFlowBucket {
    Spending,
    Income,
    Saving,
    Neutral,
}

/// Explicit economic meaning used by reports and AI. Consumers must not infer
/// refund or transfer behavior from provider-specific Activity type strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CashFlowKind {
    Expense,
    Fee,
    Refund,
    Income,
    Saving,
    InternalTransfer,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferLinkStatus {
    Linked,
    Unlinked,
    Invalid,
}

/// Canonical cash-activity row, returned by every spending read path
/// (`list()` and `search()`). Flattens the portfolio-wide `Activity` and
/// adds the spending-domain enrichments — single-select category assignment
/// and the optional event tag — so callers always get the full shape in one
/// round-trip.
///
/// Why this exists vs `Activity`: the core `Activity` struct is shared with
/// the portfolio/investments path and stays free of spending-domain
/// coupling. The enrichment fields live on the join tables
/// (`activity_taxonomy_assignments`, `activity_events`) and only the
/// spending feature's API surface joins them in.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CashActivity {
    #[serde(flatten)]
    pub activity: Activity,
    /// Accounting bucket for this activity. Categories label the bucket; they do
    /// not move the activity between Spending, Income, Saving, and Neutral.
    pub cash_flow_bucket: CashFlowBucket,
    pub cash_flow_kind: CashFlowKind,
    /// Activity-scope assignments for this row. Typically 0 or 1 (single-select).
    pub assignments: Vec<ActivityTaxonomyAssignment>,
    /// Exact category allocations. When present, these replace the single
    /// assignment for budget/report actuals.
    #[serde(default)]
    pub splits: Vec<ActivitySplit>,
    /// Spending event tag from the `activity_events` join. `None` when untagged.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// Transfer link state for TRANSFER_IN / TRANSFER_OUT rows. Distinguishes
    /// valid pairs from orphaned or malformed source groups.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_link_status: Option<TransferLinkStatus>,
    /// Human-facing parent transaction context. Activities remain the economic facts.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spending_record: Option<SpendingRecordContext>,
}

/// One human-facing transaction with all of its loaded accounting Activities.
/// Record metadata is lifted out of the child rows so clients do not regroup or
/// reconstruct it from Activity notes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingTransactionSummary {
    pub id: String,
    pub title: Option<String>,
    pub original_description: Option<String>,
    pub memo: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub review_state: SpendingRecordReviewState,
    pub merchant_id: Option<String>,
    pub merchant_name: Option<String>,
    pub source_system: Option<String>,
    pub source_scope: Option<String>,
    pub source_record_id: Option<String>,
    pub activities: Vec<CashActivity>,
}

/// Paginated response for cash-activity search.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CashActivitySearchResponse {
    pub items: Vec<CashActivity>,
    /// Record-first projection for new Spending clients. `items` remains during
    /// the compatibility rollout for Activity-oriented consumers.
    #[serde(default)]
    pub transactions: Vec<SpendingTransactionSummary>,
    /// Total rows matching the filters (for pagination UI).
    pub total_count: usize,
    /// Distinct human-facing transactions matching the filters.
    pub transaction_count: usize,
    /// Explicit alias for `total_count` while callers migrate terminology.
    pub activity_count: usize,
}
