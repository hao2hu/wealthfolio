//! Versioned semantic spending query tool.

use std::sync::Arc;

use serde::Deserialize;
use wealthfolio_spending::semantic::{
    SpendingDimension, SpendingMetric, SpendingQueryFilters, SpendingQueryPeriod,
    SpendingQueryRequest, SpendingQueryResponse,
};

use crate::env::AgentEnvironment;
use crate::scope::AgentScope;
use crate::tool::{AgentTool, AgentToolAccess, AgentToolError, AgentToolResult};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuerySpendingArgs {
    pub from: chrono::NaiveDate,
    pub to: chrono::NaiveDate,
    #[serde(default)]
    pub filters: SpendingQueryFilters,
    #[serde(default)]
    pub metrics: Vec<SpendingMetric>,
    pub group_by: Option<SpendingDimension>,
    pub reporting_unit: Option<String>,
    pub timezone: Option<String>,
    pub display_mode: Option<String>,
}

pub struct QuerySpending;

#[async_trait::async_trait]
impl AgentTool for QuerySpending {
    fn name(&self) -> &'static str {
        "query_spending"
    }

    fn description(&self) -> &'static str {
        "Query Wealthfolio's spending_facts_v1 semantic model. Returns explicit spending, refund, income, saving, transfer and fee metrics; distinct transaction and Activity counts; FX coverage; and bounded record IDs for drill-down. Label groups are marked non-additive. Defaults to posted Activities."
    }

    fn input_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "from": { "type": "string", "format": "date" },
                "to": { "type": "string", "format": "date" },
                "filters": {
                    "type": "object",
                    "properties": {
                        "accountIds": { "type": "array", "items": { "type": "string" } },
                        "categoryIds": { "type": "array", "items": { "type": "string" } },
                        "labelIds": { "type": "array", "items": { "type": "string" } },
                        "merchantIds": { "type": "array", "items": { "type": "string" } },
                        "scheduleIds": { "type": "array", "items": { "type": "string" } },
                        "statuses": { "type": "array", "items": { "type": "string", "enum": ["POSTED", "PENDING", "DRAFT", "VOID"] } }
                    },
                    "additionalProperties": false
                },
                "metrics": {
                    "type": "array",
                    "items": { "type": "string", "enum": ["grossSpending", "refunds", "netSpending", "income", "savingTransfers", "internalTransfers", "fees", "transactionCount", "activityCount"] }
                },
                "groupBy": { "type": "string", "enum": ["day", "week", "month", "year", "account", "accountType", "merchant", "category", "label", "schedule", "nativeUnit", "status"] },
                "reportingUnit": { "type": "string", "description": "Defaults to the user's base currency." },
                "timezone": { "type": "string", "description": "IANA timezone; defaults to UTC." },
                "displayMode": { "type": "string", "enum": ["full", "compact"], "description": "Use compact when this query supports another tool call; omit or use full when the user asked to see the report." }
            },
            "required": ["from", "to"],
            "additionalProperties": false
        })
    }

    fn required_scopes(&self) -> &'static [AgentScope] {
        &[AgentScope::ActivitiesRead]
    }

    fn access_level(&self) -> AgentToolAccess {
        AgentToolAccess::Read
    }

    async fn call(
        &self,
        env: Arc<dyn AgentEnvironment>,
        args: serde_json::Value,
    ) -> Result<AgentToolResult, AgentToolError> {
        let args: QuerySpendingArgs = serde_json::from_value(args)?;
        let request = SpendingQueryRequest {
            period: SpendingQueryPeriod {
                from: args.from,
                to: args.to,
                date_basis: "occurred".to_string(),
            },
            filters: args.filters,
            metrics: if args.metrics.is_empty() {
                vec![
                    SpendingMetric::NetSpending,
                    SpendingMetric::TransactionCount,
                ]
            } else {
                args.metrics
            },
            group_by: args.group_by.into_iter().collect(),
            reporting_unit: args.reporting_unit.unwrap_or_else(|| env.base_currency()),
            timezone: args.timezone.unwrap_or_else(|| env.timezone()),
        };
        let output = env
            .semantic_spending_service()
            .query(request)
            .await
            .map_err(|error| AgentToolError::ExecutionFailed(error.to_string()))?;
        Ok(AgentToolResult {
            content: tool_output_with_decimal_strings(&output)?,
        })
    }
}

fn tool_output_with_decimal_strings(
    response: &SpendingQueryResponse,
) -> Result<serde_json::Value, serde_json::Error> {
    let mut value = serde_json::to_value(response)?;
    replace_metric_decimals(&mut value["overall"], &response.overall);
    if let Some(groups) = value["groups"].as_array_mut() {
        for (json_group, group) in groups.iter_mut().zip(&response.groups) {
            replace_metric_decimals(&mut json_group["values"], &group.values);
        }
    }
    value["coverage"]["nativeExcludedTotals"] = serde_json::Value::Object(
        response
            .coverage
            .native_excluded_totals
            .iter()
            .map(|(unit, amount)| (unit.clone(), serde_json::Value::String(amount.to_string())))
            .collect(),
    );
    Ok(value)
}

fn replace_metric_decimals(
    value: &mut serde_json::Value,
    metrics: &wealthfolio_spending::semantic::SpendingMetricValues,
) {
    for (name, amount) in [
        ("grossSpending", metrics.gross_spending),
        ("refunds", metrics.refunds),
        ("netSpending", metrics.net_spending),
        ("income", metrics.income),
        ("savingTransfers", metrics.saving_transfers),
        ("internalTransfers", metrics.internal_transfers),
        ("fees", metrics.fees),
    ] {
        value[name] = serde_json::Value::String(amount.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone, Utc};
    use rust_decimal::Decimal;
    use std::collections::BTreeMap;
    use wealthfolio_spending::semantic::{
        SpendingConversionCoverage, SpendingMetricValues, SpendingQueryGroup,
    };

    #[test]
    fn output_preserves_exact_decimals_and_non_additive_group_metadata() {
        let metrics = SpendingMetricValues {
            gross_spending: Decimal::new(123456789, 8),
            refunds: Decimal::new(25, 2),
            net_spending: Decimal::new(98456789, 8),
            income: Decimal::ZERO,
            saving_transfers: Decimal::ZERO,
            internal_transfers: Decimal::ZERO,
            fees: Decimal::new(10, 3),
            transaction_count: 1,
            activity_count: 2,
        };
        let response = SpendingQueryResponse {
            semantic_version: "spending_facts_v1".to_string(),
            applied_period: SpendingQueryPeriod {
                from: NaiveDate::from_ymd_opt(2026, 8, 1).unwrap(),
                to: NaiveDate::from_ymd_opt(2026, 8, 31).unwrap(),
                date_basis: "occurred".to_string(),
            },
            applied_filters: SpendingQueryFilters::default(),
            timezone: "America/Vancouver".to_string(),
            reporting_unit: "CAD".to_string(),
            fx_as_of_policy: "occurred_at".to_string(),
            selected_metrics: vec![SpendingMetric::NetSpending],
            group_by: vec![SpendingDimension::Label],
            overall: metrics.clone(),
            record_ids: vec!["record-1".to_string()],
            groups: vec![SpendingQueryGroup {
                key: "trip".to_string(),
                label: "Trip".to_string(),
                additive: false,
                values: metrics,
                record_ids: vec!["record-1".to_string()],
            }],
            coverage: SpendingConversionCoverage {
                reporting_unit: "CAD".to_string(),
                included_activity_count: 2,
                excluded_activity_count: 1,
                coverage_ratio: 2.0 / 3.0,
                missing_conversions: vec!["POINT->CAD".to_string()],
                native_excluded_totals: BTreeMap::from([(
                    "POINT".to_string(),
                    Decimal::new(12345678901, 8),
                )]),
            },
            uncategorized_activity_count: 0,
            unreviewed_record_count: 1,
            data_as_of: Utc.with_ymd_and_hms(2026, 8, 29, 12, 0, 0).unwrap(),
        };

        let output = tool_output_with_decimal_strings(&response).unwrap();
        assert_eq!(output["semanticVersion"], "spending_facts_v1");
        assert_eq!(output["overall"]["grossSpending"], "1.23456789");
        assert_eq!(output["overall"]["fees"], "0.010");
        assert_eq!(output["overall"]["transactionCount"], 1);
        assert_eq!(output["overall"]["activityCount"], 2);
        assert_eq!(output["groups"][0]["additive"], false);
        assert_eq!(
            output["coverage"]["nativeExcludedTotals"]["POINT"],
            "123.45678901"
        );
        assert_eq!(output["coverage"]["missingConversions"][0], "POINT->CAD");
    }

    #[test]
    fn tool_is_read_only_and_requires_activity_read_scope() {
        let tool = QuerySpending;
        assert_eq!(tool.access_level(), AgentToolAccess::Read);
        assert_eq!(tool.required_scopes(), &[AgentScope::ActivitiesRead]);
    }
}
