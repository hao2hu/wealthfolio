//! Draft-only recurring spending schedule tool.

use std::sync::Arc;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use wealthfolio_core::accounts::{account_supports_purpose, Account, AccountPurpose};

use crate::env::AgentEnvironment;
use crate::scope::AgentScope;
use crate::tool::{AgentTool, AgentToolAccess, AgentToolError, AgentToolResult};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftSpendingScheduleArgs {
    pub name: String,
    pub frequency: String,
    #[serde(default = "default_interval")]
    pub interval: u32,
    pub start_date: String,
    pub end_date: Option<String>,
    pub timezone: Option<String>,
    #[serde(default)]
    pub label_ids: Vec<String>,
    pub activities: Vec<DraftScheduleActivityArgs>,
    pub notes: Option<String>,
}

fn default_interval() -> u32 {
    1
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleActivityArgs {
    pub account: String,
    pub activity_type: String,
    pub amount: String,
    pub currency: Option<String>,
    pub subtype: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleAccountOption {
    pub id: String,
    pub name: String,
    pub currency: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleActivity {
    pub account_id: Option<String>,
    pub account_name: Option<String>,
    pub activity_type: String,
    pub subtype: Option<String>,
    pub amount: String,
    pub currency: String,
    pub notes: Option<String>,
    pub role: String,
    pub category_assignments: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingScheduleDraft {
    pub id: Option<String>,
    pub name: String,
    pub timezone: String,
    pub frequency: String,
    pub interval: u32,
    pub start_date: String,
    pub end_date: Option<String>,
    pub template: SpendingScheduleDraftTemplate,
    pub predecessor_id: Option<String>,
    pub source_system: Option<String>,
    pub source_record_id: Option<String>,
    pub needs_review: bool,
    pub review_reason: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingScheduleDraftTemplate {
    pub title: Option<String>,
    pub memo: Option<String>,
    pub activities: Vec<DraftScheduleActivity>,
    pub label_ids: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleValidationError {
    pub field: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleValidation {
    pub is_valid: bool,
    pub missing_fields: Vec<String>,
    pub errors: Vec<DraftScheduleValidationError>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftSpendingScheduleOutput {
    pub draft: SpendingScheduleDraft,
    pub validation: DraftScheduleValidation,
    pub available_accounts: Vec<DraftScheduleAccountOption>,
    pub confirmation_required: bool,
}

pub struct DraftSpendingSchedule;

impl DraftSpendingSchedule {
    fn build_output(
        env: &dyn AgentEnvironment,
        args: DraftSpendingScheduleArgs,
    ) -> Result<DraftSpendingScheduleOutput, AgentToolError> {
        let accounts = env
            .account_service()
            .get_active_non_archived_accounts()
            .map_err(|error| AgentToolError::ExecutionFailed(error.to_string()))?;
        let spending_accounts: Vec<&Account> = accounts
            .iter()
            .filter(|account| {
                account_supports_purpose(&account.account_type, AccountPurpose::Spending)
            })
            .collect();
        let available_accounts = spending_accounts
            .iter()
            .map(|account| DraftScheduleAccountOption {
                id: account.id.clone(),
                name: account.name.clone(),
                currency: account.currency.clone(),
            })
            .collect();

        let mut missing_fields = Vec::new();
        let mut errors = Vec::new();
        let name = args.name.trim().to_string();
        if name.is_empty() {
            missing_fields.push("name".to_string());
        }

        let frequency = args.frequency.trim().to_lowercase();
        if !matches!(
            frequency.as_str(),
            "daily" | "weekly" | "monthly" | "yearly"
        ) {
            errors.push(validation_error(
                "frequency",
                "Frequency must be daily, weekly, monthly, or yearly.",
            ));
        }
        if args.interval == 0 {
            errors.push(validation_error("interval", "Interval must be positive."));
        }

        let timezone = args.timezone.unwrap_or_else(|| env.timezone());
        if timezone.parse::<chrono_tz::Tz>().is_err() {
            errors.push(validation_error(
                "timezone",
                "Timezone must be a valid IANA timezone.",
            ));
        }

        let start = NaiveDate::parse_from_str(&args.start_date, "%Y-%m-%d");
        if start.is_err() {
            errors.push(validation_error(
                "startDate",
                "Start date must use YYYY-MM-DD.",
            ));
        }
        let parsed_end = args
            .end_date
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .map(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d"));
        if parsed_end.as_ref().is_some_and(Result::is_err) {
            errors.push(validation_error("endDate", "End date must use YYYY-MM-DD."));
        }
        if let (Ok(start), Some(Ok(end))) = (start, parsed_end.as_ref()) {
            if *end < start {
                errors.push(validation_error(
                    "endDate",
                    "End date cannot precede the start date.",
                ));
            }
        }

        if args.activities.is_empty() {
            missing_fields.push("activities".to_string());
        }
        let activities = args
            .activities
            .into_iter()
            .enumerate()
            .map(|(index, activity)| {
                normalize_activity(
                    activity,
                    index,
                    &spending_accounts,
                    &mut missing_fields,
                    &mut errors,
                )
            })
            .collect();

        let validation = DraftScheduleValidation {
            is_valid: missing_fields.is_empty() && errors.is_empty(),
            missing_fields,
            errors,
        };
        Ok(DraftSpendingScheduleOutput {
            draft: SpendingScheduleDraft {
                id: None,
                name: name.clone(),
                timezone,
                frequency,
                interval: args.interval,
                start_date: args.start_date,
                end_date: args.end_date.filter(|value| !value.trim().is_empty()),
                template: SpendingScheduleDraftTemplate {
                    title: Some(name),
                    memo: args.notes,
                    activities,
                    label_ids: args.label_ids,
                },
                predecessor_id: None,
                source_system: None,
                source_record_id: None,
                needs_review: false,
                review_reason: None,
            },
            validation,
            available_accounts,
            confirmation_required: true,
        })
    }
}

fn normalize_activity(
    args: DraftScheduleActivityArgs,
    index: usize,
    accounts: &[&Account],
    missing_fields: &mut Vec<String>,
    errors: &mut Vec<DraftScheduleValidationError>,
) -> DraftScheduleActivity {
    let account = resolve_account(args.account.trim(), accounts);
    if account.is_none() {
        missing_fields.push(format!("activities[{index}].account"));
    }
    let activity_type = args.activity_type.trim().to_uppercase();
    let role = match activity_type.as_str() {
        "WITHDRAWAL" => "payment",
        "DEPOSIT" | "CREDIT" => "receipt",
        "FEE" => "fee",
        "TAX" => "tax",
        "TRANSFER_OUT" => "transfer_out",
        "TRANSFER_IN" => "transfer_in",
        _ => {
            errors.push(validation_error(
                &format!("activities[{index}].activityType"),
                "Activity type must be WITHDRAWAL, DEPOSIT, CREDIT, FEE, TAX, TRANSFER_OUT, or TRANSFER_IN.",
            ));
            "payment"
        }
    };
    if args
        .amount
        .parse::<Decimal>()
        .map_or(true, |amount| amount <= Decimal::ZERO)
    {
        errors.push(validation_error(
            &format!("activities[{index}].amount"),
            "Amount must be a positive decimal string.",
        ));
    }
    let currency = args
        .currency
        .filter(|value| !value.trim().is_empty())
        .or_else(|| account.map(|value| value.currency.clone()))
        .unwrap_or_default()
        .trim()
        .to_uppercase();
    if !wealthfolio_core::units::is_valid_unit_code(&currency) {
        errors.push(validation_error(
            &format!("activities[{index}].currency"),
            "Currency must be a valid unit code.",
        ));
    }

    DraftScheduleActivity {
        account_id: account.map(|value| value.id.clone()),
        account_name: account.map(|value| value.name.clone()),
        activity_type,
        subtype: args.subtype,
        amount: args.amount,
        currency,
        notes: args.notes,
        role: role.to_string(),
        category_assignments: Vec::new(),
    }
}

fn resolve_account<'a>(hint: &str, accounts: &'a [&Account]) -> Option<&'a Account> {
    if hint.is_empty() {
        return (accounts.len() == 1).then_some(accounts[0]);
    }
    if let Some(account) = accounts.iter().find(|account| account.id == hint) {
        return Some(account);
    }
    let lower = hint.to_lowercase();
    if let Some(account) = accounts
        .iter()
        .find(|account| account.name.to_lowercase() == lower)
    {
        return Some(account);
    }
    let matches: Vec<_> = accounts
        .iter()
        .filter(|account| account.name.to_lowercase().contains(&lower))
        .collect();
    (matches.len() == 1).then_some(matches[0])
}

fn validation_error(field: &str, message: &str) -> DraftScheduleValidationError {
    DraftScheduleValidationError {
        field: field.to_string(),
        message: message.to_string(),
    }
}

#[async_trait::async_trait]
impl AgentTool for DraftSpendingSchedule {
    fn name(&self) -> &'static str {
        "draft_spending_schedule"
    }

    fn description(&self) -> &'static str {
        "Prepare a reviewable recurring spending schedule for explicit user confirmation. This tool never creates or changes a schedule. Resolve relative dates to YYYY-MM-DD. Use get_accounts first when the account is unknown; every activity amount must be an exact decimal string. Use two activities for a transfer, one TRANSFER_OUT and one TRANSFER_IN."
    }

    fn input_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "frequency": { "type": "string", "enum": ["daily", "weekly", "monthly", "yearly"] },
                "interval": { "type": "integer", "minimum": 1, "default": 1 },
                "startDate": { "type": "string", "format": "date" },
                "endDate": { "type": "string", "format": "date" },
                "timezone": { "type": "string", "description": "IANA timezone; defaults to the app timezone." },
                "labelIds": { "type": "array", "items": { "type": "string" }, "default": [] },
                "notes": { "type": "string" },
                "activities": {
                    "type": "array",
                    "minItems": 1,
                    "items": {
                        "type": "object",
                        "properties": {
                            "account": { "type": "string", "description": "Account name or stable ID." },
                            "activityType": { "type": "string", "enum": ["WITHDRAWAL", "DEPOSIT", "CREDIT", "FEE", "TAX", "TRANSFER_OUT", "TRANSFER_IN"] },
                            "amount": { "type": "string", "description": "Positive exact decimal string." },
                            "currency": { "type": "string", "description": "Defaults to the resolved account unit." },
                            "subtype": { "type": "string" },
                            "notes": { "type": "string" }
                        },
                        "required": ["account", "activityType", "amount"],
                        "additionalProperties": false
                    }
                }
            },
            "required": ["name", "frequency", "startDate", "activities"],
            "additionalProperties": false
        })
    }

    fn required_scopes(&self) -> &'static [AgentScope] {
        &[AgentScope::AccountsRead, AgentScope::ActivitiesDraft]
    }

    fn access_level(&self) -> AgentToolAccess {
        AgentToolAccess::Draft
    }

    fn sanitize_args_for_audit(&self, _args: &serde_json::Value) -> serde_json::Value {
        serde_json::json!("[redacted]")
    }

    async fn call(
        &self,
        env: Arc<dyn AgentEnvironment>,
        args: serde_json::Value,
    ) -> Result<AgentToolResult, AgentToolError> {
        let args: DraftSpendingScheduleArgs = serde_json::from_value(args)?;
        Ok(AgentToolResult {
            content: serde_json::to_value(Self::build_output(env.as_ref(), args)?)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_is_draft_only_and_requires_confirmation() {
        let tool = DraftSpendingSchedule;
        assert_eq!(tool.access_level(), AgentToolAccess::Draft);
        assert!(tool.description().contains("never creates or changes"));
        assert_eq!(tool.name(), "draft_spending_schedule");
    }

    #[test]
    fn schema_requires_target_shaped_schedule_fields() {
        let schema = DraftSpendingSchedule.input_schema();
        assert_eq!(
            schema["required"],
            serde_json::json!(["name", "frequency", "startDate", "activities"])
        );
        assert_eq!(
            schema["properties"]["activities"]["items"]["properties"]["amount"]["type"],
            "string"
        );
    }

    #[test]
    fn output_contract_always_requires_confirmation() {
        let output = DraftSpendingScheduleOutput {
            draft: SpendingScheduleDraft {
                id: None,
                name: "Rent".to_string(),
                timezone: "America/Vancouver".to_string(),
                frequency: "monthly".to_string(),
                interval: 1,
                start_date: "2026-09-01".to_string(),
                end_date: None,
                template: SpendingScheduleDraftTemplate {
                    title: Some("Rent".to_string()),
                    memo: None,
                    activities: Vec::new(),
                    label_ids: Vec::new(),
                },
                predecessor_id: None,
                source_system: None,
                source_record_id: None,
                needs_review: false,
                review_reason: None,
            },
            validation: DraftScheduleValidation {
                is_valid: false,
                missing_fields: vec!["activities".to_string()],
                errors: Vec::new(),
            },
            available_accounts: Vec::new(),
            confirmation_required: true,
        };
        let value = serde_json::to_value(output).unwrap();
        assert_eq!(value["confirmationRequired"], true);
        assert_eq!(value["validation"]["isValid"], false);
    }
}
