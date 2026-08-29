//! Read-only recurring spending schedule tool.

use std::sync::Arc;

use chrono::{Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::env::AgentEnvironment;
use crate::scope::AgentScope;
use crate::tool::{AgentTool, AgentToolAccess, AgentToolError, AgentToolResult};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListUpcomingSpendingSchedulesArgs {
    pub through: Option<NaiveDate>,
    #[serde(default)]
    pub include_inactive: bool,
    pub display_mode: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScheduleAmountDto {
    amount: String,
    unit: String,
    account_id: String,
    cash_flow_type: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScheduleOccurrenceDto {
    id: String,
    scheduled_for: NaiveDate,
    status: String,
    spending_record_id: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UpcomingScheduleDto {
    id: String,
    name: String,
    status: String,
    timezone: String,
    frequency: String,
    interval: u32,
    next_occurrence: NaiveDate,
    end_date: Option<NaiveDate>,
    needs_review: bool,
    review_reason: Option<String>,
    label_ids: Vec<String>,
    amounts: Vec<ScheduleAmountDto>,
    occurrences: Vec<ScheduleOccurrenceDto>,
}

pub struct ListUpcomingSpendingSchedules;

#[async_trait::async_trait]
impl AgentTool for ListUpcomingSpendingSchedules {
    fn name(&self) -> &'static str {
        "list_upcoming_spending_schedules"
    }

    fn description(&self) -> &'static str {
        "List recurring spending schedules and already-materialized occurrences through a date. This is read-only and does not generate transactions. Amounts are returned as decimal strings with explicit units."
    }

    fn input_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "through": { "type": "string", "format": "date", "description": "Defaults to 90 days from today." },
                "includeInactive": { "type": "boolean", "default": false },
                "displayMode": { "type": "string", "enum": ["full", "compact"], "description": "Use compact when this lookup supports another tool call; omit or use full when the user asked to see schedules." }
            },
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
        let args: ListUpcomingSpendingSchedulesArgs = serde_json::from_value(args)?;
        let through = args
            .through
            .unwrap_or_else(|| Utc::now().date_naive() + Duration::days(90));
        let today = Utc::now().date_naive();
        let service = env.spending_schedule_service();
        let schedules = service
            .list()
            .await
            .map_err(|error| AgentToolError::ExecutionFailed(error.to_string()))?;
        let occurrences = service
            .list_occurrences(None, Some(through))
            .await
            .map_err(|error| AgentToolError::ExecutionFailed(error.to_string()))?;

        let output: Vec<UpcomingScheduleDto> = schedules
            .into_iter()
            .filter(|schedule| {
                args.include_inactive
                    || schedule.status
                        == wealthfolio_spending::schedules::SpendingScheduleStatus::Active
            })
            .map(|schedule| {
                let schedule_occurrences = occurrences
                    .iter()
                    .filter(|occurrence| {
                        occurrence.schedule_id == schedule.id
                            && occurrence.scheduled_for >= today
                            && occurrence.scheduled_for <= through
                    })
                    .take(100)
                    .map(|occurrence| ScheduleOccurrenceDto {
                        id: occurrence.id.clone(),
                        scheduled_for: occurrence.scheduled_for,
                        status: occurrence.status.as_str().to_string(),
                        spending_record_id: occurrence.spending_record_id.clone(),
                    })
                    .collect();
                UpcomingScheduleDto {
                    id: schedule.id,
                    name: schedule.name,
                    status: schedule.status.as_str().to_string(),
                    timezone: schedule.timezone,
                    frequency: schedule.frequency.as_str().to_string(),
                    interval: schedule.interval,
                    next_occurrence: schedule.next_occurrence,
                    end_date: schedule.end_date,
                    needs_review: schedule.needs_review,
                    review_reason: schedule.review_reason,
                    label_ids: schedule.template.label_ids,
                    amounts: schedule
                        .template
                        .activities
                        .into_iter()
                        .map(|activity| ScheduleAmountDto {
                            amount: activity.amount.to_string(),
                            unit: activity.currency,
                            account_id: activity.account_id,
                            cash_flow_type: activity.activity_type,
                        })
                        .collect(),
                    occurrences: schedule_occurrences,
                }
            })
            .collect();
        Ok(AgentToolResult {
            content: serde_json::to_value(output)?,
        })
    }
}
