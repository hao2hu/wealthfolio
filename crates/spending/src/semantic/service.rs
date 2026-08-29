use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use anyhow::{bail, Result};
use async_trait::async_trait;
use chrono::{Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use rust_decimal::Decimal;
use wealthfolio_core::accounts::AccountRepositoryTrait;
use wealthfolio_core::activities::ActivityStatus;
use wealthfolio_core::fx::FxServiceTrait;

use super::model::*;
use crate::cash_activities::{
    CashActivity, CashActivityFilter, CashActivityServiceTrait, CashFlowKind,
};
use crate::labels::{SpendingLabel, SpendingLabelRepositoryTrait};
use crate::records::SpendingRecordReviewState;

const SEMANTIC_VERSION: &str = "spending_facts_v1";
const UNCATEGORIZED: &str = "__uncategorized__";
const UNASSIGNED: &str = "__unassigned__";
const MAX_DRILL_DOWN_IDS: usize = 100;

#[async_trait]
pub trait SemanticSpendingServiceTrait: Send + Sync {
    async fn query(&self, request: SpendingQueryRequest) -> Result<SpendingQueryResponse>;
}

pub struct SemanticSpendingService {
    cash_activities: Arc<dyn CashActivityServiceTrait>,
    labels: Arc<dyn SpendingLabelRepositoryTrait>,
    accounts: Arc<dyn AccountRepositoryTrait>,
    fx: Arc<dyn FxServiceTrait>,
}

impl SemanticSpendingService {
    pub fn new(
        cash_activities: Arc<dyn CashActivityServiceTrait>,
        labels: Arc<dyn SpendingLabelRepositoryTrait>,
        accounts: Arc<dyn AccountRepositoryTrait>,
        fx: Arc<dyn FxServiceTrait>,
    ) -> Self {
        Self {
            cash_activities,
            labels,
            accounts,
            fx,
        }
    }

    async fn query_inner(&self, request: SpendingQueryRequest) -> Result<SpendingQueryResponse> {
        validate_request(&request)?;
        let timezone: Tz = request.timezone.parse().unwrap_or(chrono_tz::UTC);
        // Widen by one UTC day, then apply the exact local-date predicate below.
        // Every IANA offset is within this guard band, avoiding a full-history read.
        let query_start = request
            .period
            .from
            .checked_sub_signed(chrono::Duration::days(1))
            .ok_or_else(|| anyhow::anyhow!("period.from is out of range"))?
            .and_hms_opt(0, 0, 0)
            .expect("valid midnight")
            .and_utc()
            .to_rfc3339();
        let query_end = request
            .period
            .to
            .checked_add_signed(chrono::Duration::days(1))
            .ok_or_else(|| anyhow::anyhow!("period.to is out of range"))?
            .and_hms_opt(23, 59, 59)
            .expect("valid end of day")
            .and_utc()
            .to_rfc3339();
        let activities = self
            .cash_activities
            .list(CashActivityFilter {
                account_ids: optional_vec(&request.filters.account_ids),
                start_date: Some(query_start),
                end_date: Some(query_end),
                activity_types: None,
            })
            .await?;

        let activity_ids: Vec<String> = activities
            .iter()
            .map(|row| row.activity.id.clone())
            .collect();
        let labels_by_activity = self.labels.list_for_activities(&activity_ids).await?;
        let label_names: HashMap<String, String> = self
            .labels
            .list(true)
            .await?
            .into_iter()
            .map(|label| (label.id, label.name))
            .collect();
        let account_ids: Vec<String> = activities
            .iter()
            .map(|row| row.activity.account_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let account_types: HashMap<String, String> = self
            .accounts
            .list(None, Some(true), Some(&account_ids))
            .map_err(|error| anyhow::anyhow!(error.to_string()))?
            .into_iter()
            .map(|account| (account.id, account.account_type))
            .collect();

        let mut overall = Accumulator::default();
        let mut groups: BTreeMap<String, GroupAccumulator> = BTreeMap::new();
        let mut included = 0usize;
        let mut excluded = 0usize;
        let mut missing = HashSet::new();
        let mut native_excluded = BTreeMap::<String, Decimal>::new();
        let mut uncategorized = 0usize;
        let mut unreviewed_records = HashSet::new();

        for row in activities {
            let local_date = row
                .activity
                .activity_date
                .with_timezone(&timezone)
                .date_naive();
            if local_date < request.period.from || local_date > request.period.to {
                continue;
            }
            if !status_matches(&row.activity.status, &request.filters.statuses) {
                continue;
            }
            let row_labels = labels_by_activity
                .get(&row.activity.id)
                .cloned()
                .unwrap_or_default();
            if !request.filters.label_ids.is_empty()
                && !row_labels
                    .iter()
                    .any(|label| request.filters.label_ids.contains(&label.id))
            {
                continue;
            }
            let category_ids = category_ids(&row);
            if !request.filters.category_ids.is_empty()
                && !category_ids
                    .iter()
                    .any(|id| request.filters.category_ids.contains(id))
            {
                continue;
            }
            let merchant_id = row
                .spending_record
                .as_ref()
                .and_then(|record| record.merchant_id.as_ref());
            if !request.filters.merchant_ids.is_empty()
                && !merchant_id.is_some_and(|id| request.filters.merchant_ids.contains(id))
            {
                continue;
            }
            let schedule_id = schedule_id(&row);
            if !request.filters.schedule_ids.is_empty()
                && !schedule_id.is_some_and(|id| request.filters.schedule_ids.contains(id))
            {
                continue;
            }

            if category_ids.is_empty() {
                uncategorized += 1;
            }
            if row
                .spending_record
                .as_ref()
                .is_some_and(|record| record.review_state == SpendingRecordReviewState::NeedsReview)
            {
                unreviewed_records.insert(record_id(&row));
            }

            let native_amount = row.activity.amount.unwrap_or(Decimal::ZERO).abs();
            let converted = if row
                .activity
                .currency
                .eq_ignore_ascii_case(&request.reporting_unit)
            {
                Some(native_amount)
            } else {
                self.fx
                    .convert_currency_for_date(
                        native_amount,
                        &row.activity.currency,
                        &request.reporting_unit,
                        local_date,
                    )
                    .ok()
            };
            let Some(converted_amount) = converted else {
                excluded += 1;
                missing.insert(format!(
                    "{}->{}@{}",
                    row.activity.currency, request.reporting_unit, local_date
                ));
                *native_excluded
                    .entry(row.activity.currency.clone())
                    .or_default() += native_amount;
                overall.add_counts(&row);
                if let Some(dimension) = request.group_by.first() {
                    for spec in group_specs(
                        *dimension,
                        &row,
                        local_date,
                        &row_labels,
                        &label_names,
                        &account_types,
                        native_amount,
                    ) {
                        groups
                            .entry(spec.key)
                            .or_insert_with(|| GroupAccumulator::new(spec.label, spec.additive))
                            .values
                            .add_counts(&row);
                    }
                }
                continue;
            };
            included += 1;
            overall.add(&row, converted_amount, Decimal::ONE);

            if let Some(dimension) = request.group_by.first() {
                for spec in group_specs(
                    *dimension,
                    &row,
                    local_date,
                    &row_labels,
                    &label_names,
                    &account_types,
                    native_amount,
                ) {
                    let group = groups.entry(spec.key.clone()).or_insert_with(|| {
                        GroupAccumulator::new(spec.label.clone(), spec.additive)
                    });
                    group.values.add(&row, converted_amount, spec.amount_factor);
                }
            }
        }

        let denominator = included + excluded;
        let coverage_ratio = if denominator == 0 {
            1.0
        } else {
            included as f64 / denominator as f64
        };
        let response_groups = groups
            .into_iter()
            .map(|(key, group)| SpendingQueryGroup {
                key,
                label: group.label,
                additive: group.additive,
                record_ids: bounded_ids(group.values.record_ids.clone()),
                values: group.values.finish(),
            })
            .collect();

        Ok(SpendingQueryResponse {
            semantic_version: SEMANTIC_VERSION.to_string(),
            applied_period: request.period,
            applied_filters: request.filters,
            timezone: timezone.name().to_string(),
            reporting_unit: request.reporting_unit.clone(),
            fx_as_of_policy: "activity_local_date_nearest_available_rate".to_string(),
            selected_metrics: request.metrics,
            group_by: request.group_by,
            record_ids: bounded_ids(overall.record_ids.clone()),
            overall: overall.finish(),
            groups: response_groups,
            coverage: SpendingConversionCoverage {
                reporting_unit: request.reporting_unit,
                included_activity_count: included,
                excluded_activity_count: excluded,
                coverage_ratio,
                missing_conversions: {
                    let mut values: Vec<String> = missing.into_iter().collect();
                    values.sort();
                    values
                },
                native_excluded_totals: native_excluded,
            },
            uncategorized_activity_count: uncategorized,
            unreviewed_record_count: unreviewed_records.len(),
            data_as_of: Utc::now(),
        })
    }
}

#[async_trait]
impl SemanticSpendingServiceTrait for SemanticSpendingService {
    async fn query(&self, request: SpendingQueryRequest) -> Result<SpendingQueryResponse> {
        self.query_inner(request).await
    }
}

fn validate_request(request: &SpendingQueryRequest) -> Result<()> {
    if request.period.from > request.period.to {
        bail!("period.from must be on or before period.to");
    }
    if request.period.date_basis != "occurred" {
        bail!("spending_facts_v1 only supports the occurred date basis");
    }
    if request.reporting_unit.trim().is_empty() {
        bail!("reportingUnit is required");
    }
    if request.group_by.len() > 1 {
        bail!("spending_facts_v1 supports at most one groupBy dimension");
    }
    Ok(())
}

fn optional_vec(values: &[String]) -> Option<Vec<String>> {
    (!values.is_empty()).then(|| values.to_vec())
}

fn status_name(status: &ActivityStatus) -> &'static str {
    match status {
        ActivityStatus::Posted => "POSTED",
        ActivityStatus::Pending => "PENDING",
        ActivityStatus::Draft => "DRAFT",
        ActivityStatus::Void => "VOID",
    }
}

fn status_matches(status: &ActivityStatus, requested: &[String]) -> bool {
    if requested.is_empty() {
        return *status == ActivityStatus::Posted;
    }
    requested
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(status_name(status)))
}

fn record_id(row: &CashActivity) -> String {
    row.spending_record
        .as_ref()
        .map(|record| record.id.clone())
        .unwrap_or_else(|| row.activity.id.clone())
}

fn schedule_id(row: &CashActivity) -> Option<&String> {
    row.spending_record.as_ref().and_then(|record| {
        (record.source_system.as_deref() == Some("SCHEDULE"))
            .then_some(record.source_scope.as_ref())
            .flatten()
    })
}

fn category_ids(row: &CashActivity) -> Vec<String> {
    if !row.splits.is_empty() {
        return row
            .splits
            .iter()
            .map(|split| split.category_id.clone())
            .collect();
    }
    row.assignments
        .iter()
        .map(|assignment| assignment.category_id.clone())
        .collect()
}

struct GroupSpec {
    key: String,
    label: String,
    additive: bool,
    amount_factor: Decimal,
}

#[allow(clippy::too_many_arguments)]
fn group_specs(
    dimension: SpendingDimension,
    row: &CashActivity,
    date: NaiveDate,
    labels: &[SpendingLabel],
    label_names: &HashMap<String, String>,
    account_types: &HashMap<String, String>,
    native_amount: Decimal,
) -> Vec<GroupSpec> {
    let single = |key: String, label: String| {
        vec![GroupSpec {
            key,
            label,
            additive: true,
            amount_factor: Decimal::ONE,
        }]
    };
    match dimension {
        SpendingDimension::Day => single(date.to_string(), date.to_string()),
        SpendingDimension::Week => {
            let week = date.iso_week();
            let key = format!("{}-W{:02}", week.year(), week.week());
            single(key.clone(), key)
        }
        SpendingDimension::Month => {
            let key = format!("{:04}-{:02}", date.year(), date.month());
            single(key.clone(), key)
        }
        SpendingDimension::Year => single(date.year().to_string(), date.year().to_string()),
        SpendingDimension::Account => single(
            row.activity.account_id.clone(),
            row.activity.account_id.clone(),
        ),
        SpendingDimension::AccountType => {
            let value = account_types
                .get(&row.activity.account_id)
                .cloned()
                .unwrap_or_else(|| "unknown".to_string());
            single(value.clone(), value)
        }
        SpendingDimension::Merchant => {
            let value = row
                .spending_record
                .as_ref()
                .and_then(|record| record.merchant_id.clone())
                .unwrap_or_else(|| UNASSIGNED.to_string());
            single(value.clone(), value)
        }
        SpendingDimension::Category => {
            if !row.splits.is_empty() {
                return row
                    .splits
                    .iter()
                    .map(|split| GroupSpec {
                        key: split.category_id.clone(),
                        label: split.category_id.clone(),
                        additive: true,
                        amount_factor: if native_amount.is_zero() {
                            Decimal::ZERO
                        } else {
                            split.amount.abs() / native_amount
                        },
                    })
                    .collect();
            }
            let value = row
                .assignments
                .first()
                .map(|assignment| assignment.category_id.clone())
                .unwrap_or_else(|| UNCATEGORIZED.to_string());
            single(value.clone(), value)
        }
        SpendingDimension::Label => {
            if labels.is_empty() {
                return vec![GroupSpec {
                    key: UNASSIGNED.to_string(),
                    label: "Unlabeled".to_string(),
                    additive: false,
                    amount_factor: Decimal::ONE,
                }];
            }
            labels
                .iter()
                .map(|label| GroupSpec {
                    key: label.id.clone(),
                    label: label_names
                        .get(&label.id)
                        .cloned()
                        .unwrap_or_else(|| label.name.clone()),
                    additive: false,
                    amount_factor: Decimal::ONE,
                })
                .collect()
        }
        SpendingDimension::Schedule => {
            let value = schedule_id(row)
                .cloned()
                .unwrap_or_else(|| UNASSIGNED.to_string());
            single(value.clone(), value)
        }
        SpendingDimension::NativeUnit => {
            single(row.activity.currency.clone(), row.activity.currency.clone())
        }
        SpendingDimension::Status => {
            let value = status_name(&row.activity.status).to_string();
            single(value.clone(), value)
        }
    }
}

#[derive(Default)]
struct Accumulator {
    values: SpendingMetricValues,
    record_ids: HashSet<String>,
    activity_ids: HashSet<String>,
}

impl Accumulator {
    fn add(&mut self, row: &CashActivity, amount: Decimal, factor: Decimal) {
        let allocated = amount * factor;
        match row.cash_flow_kind {
            CashFlowKind::Expense => self.values.gross_spending += allocated,
            CashFlowKind::Fee => {
                self.values.gross_spending += allocated;
                self.values.fees += allocated;
            }
            CashFlowKind::Refund => self.values.refunds += allocated,
            CashFlowKind::Income => self.values.income += allocated,
            CashFlowKind::Saving => self.values.saving_transfers += allocated,
            CashFlowKind::InternalTransfer => self.values.internal_transfers += allocated,
            CashFlowKind::Ignored => {}
        }
        self.add_counts(row);
    }

    fn add_counts(&mut self, row: &CashActivity) {
        self.record_ids.insert(record_id(row));
        self.activity_ids.insert(row.activity.id.clone());
    }

    fn finish(mut self) -> SpendingMetricValues {
        self.values.net_spending = self.values.gross_spending - self.values.refunds;
        self.values.transaction_count = self.record_ids.len();
        self.values.activity_count = self.activity_ids.len();
        self.values
    }
}

struct GroupAccumulator {
    label: String,
    additive: bool,
    values: Accumulator,
}

impl GroupAccumulator {
    fn new(label: String, additive: bool) -> Self {
        Self {
            label,
            additive,
            values: Accumulator::default(),
        }
    }
}

fn bounded_ids(ids: HashSet<String>) -> Vec<String> {
    let mut ids: Vec<String> = ids.into_iter().collect();
    ids.sort();
    ids.truncate(MAX_DRILL_DOWN_IDS);
    ids
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;
    use wealthfolio_core::activities::Activity;

    use crate::cash_activities::model::CashFlowBucket;
    use crate::records::{SpendingRecordActivityRole, SpendingRecordContext};

    fn row(id: &str, record_id: &str, kind: CashFlowKind, amount: i64) -> CashActivity {
        let now = DateTime::parse_from_rfc3339("2026-01-10T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        CashActivity {
            activity: Activity {
                id: id.to_string(),
                account_id: "account-1".to_string(),
                asset_id: None,
                activity_type: "WITHDRAWAL".to_string(),
                activity_type_override: None,
                source_type: None,
                subtype: None,
                status: ActivityStatus::Posted,
                activity_date: now,
                settlement_date: None,
                quantity: None,
                unit_price: None,
                amount: Some(Decimal::new(amount, 0)),
                fee: None,
                tax: None,
                currency: "CAD".to_string(),
                fx_rate: None,
                notes: None,
                metadata: None,
                source_system: None,
                source_record_id: None,
                source_group_id: None,
                idempotency_key: None,
                import_run_id: None,
                is_user_modified: false,
                needs_review: false,
                created_at: now,
                updated_at: now,
            },
            cash_flow_bucket: CashFlowBucket::Spending,
            cash_flow_kind: kind,
            assignments: Vec::new(),
            splits: Vec::new(),
            event_id: None,
            transfer_link_status: None,
            spending_record: Some(SpendingRecordContext {
                id: record_id.to_string(),
                title: Some("Composite".to_string()),
                original_description: None,
                memo: None,
                occurred_at: now,
                review_state: SpendingRecordReviewState::Confirmed,
                activity_role: SpendingRecordActivityRole::Payment,
                activity_count: 2,
                merchant_id: None,
                merchant_name: None,
                source_system: None,
                source_scope: None,
                source_record_id: None,
            }),
        }
    }

    #[test]
    fn semantic_counts_distinguish_composite_transactions_from_activities() {
        let mut totals = Accumulator::default();
        totals.add(
            &row("activity-1", "record-1", CashFlowKind::Expense, 10),
            Decimal::new(10, 0),
            Decimal::ONE,
        );
        totals.add(
            &row("activity-2", "record-1", CashFlowKind::Fee, 2),
            Decimal::new(2, 0),
            Decimal::ONE,
        );

        let values = totals.finish();
        assert_eq!(values.gross_spending, Decimal::new(12, 0));
        assert_eq!(values.fees, Decimal::new(2, 0));
        assert_eq!(values.net_spending, Decimal::new(12, 0));
        assert_eq!(values.transaction_count, 1);
        assert_eq!(values.activity_count, 2);
    }

    #[test]
    fn refunds_reduce_net_spending_without_hiding_gross() {
        let mut totals = Accumulator::default();
        totals.add(
            &row("charge", "charge-record", CashFlowKind::Expense, 25),
            Decimal::new(25, 0),
            Decimal::ONE,
        );
        totals.add(
            &row("refund", "refund-record", CashFlowKind::Refund, 7),
            Decimal::new(7, 0),
            Decimal::ONE,
        );

        let values = totals.finish();
        assert_eq!(values.gross_spending, Decimal::new(25, 0));
        assert_eq!(values.refunds, Decimal::new(7, 0));
        assert_eq!(values.net_spending, Decimal::new(18, 0));
    }
}
