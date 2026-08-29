use std::collections::HashMap;
use std::sync::Arc;

use crate::context::ServiceContext;
use chrono::NaiveDate;
use log::{debug, info, warn};
use serde::Deserialize;
use tauri::State;
use wealthfolio_core::activities::Activity;
use wealthfolio_core::units::{NewUnit, NewUnitValuation, Unit, UnitValuation};
use wealthfolio_spending::activity_assignments::{
    ActivityTaxonomyAssignment, BulkCategoryAssignment,
};
use wealthfolio_spending::activity_splits::{ActivitySplit, NewActivitySplit};
use wealthfolio_spending::analytics::{
    EventSpendingSummary, EventSummariesRequest, LabelSpendingSummary, LabelSummariesRequest,
    MonthlyReport, ReportRequest,
};
use wealthfolio_spending::budget::{
    BudgetSnapshot, NewBudgetGroup, NewBudgetRolloverSetting, NewBudgetTarget, UpdateBudgetGroup,
};
use wealthfolio_spending::cash_activities::{
    CashActivity, CashActivityFilter, CashActivitySearchRequest, CashActivitySearchResponse,
};
use wealthfolio_spending::categorization_rules::{
    CategorizationRule, CategorizationRulesService, ImportPresetResult, NewCategorizationRule,
    RemovePresetResult, RulePresetSummary, UpdateCategorizationRule,
};
use wealthfolio_spending::events::{Event, EventType, NewEvent, NewEventType, UpdateEvent};
use wealthfolio_spending::insight::{SpendingInsight, SpendingInsightRequest};
use wealthfolio_spending::labels::{
    NewSpendingLabel, SpendingActivityLabel, SpendingLabel, SpendingLabelAssignmentSource,
    SpendingLabelReviewState,
};
use wealthfolio_spending::records::{
    NewSpendingRecord, SpendingMerchant, SpendingMerchantAlias, SpendingRecordDetail,
    SpendingRecordLink, SpendingRecordLinkType, SpendingRecordMetadataSource, UpdateSpendingRecord,
};
use wealthfolio_spending::schedules::{
    NewSpendingSchedule, SpendingSchedule, SpendingScheduleOccurrence, SpendingScheduleStatus,
};
use wealthfolio_spending::semantic::{
    SemanticSpendingServiceTrait, SpendingQueryRequest, SpendingQueryResponse,
};
use wealthfolio_spending::settings::{SpendingSettings, SpendingSettingsUpdate};

const MAX_BULK_CATEGORY_ASSIGNMENTS: usize = 1_000;

#[tauri::command]
pub async fn list_units(
    include_archived: Option<bool>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<Unit>, String> {
    state
        .unit_service()
        .list(include_archived.unwrap_or(false))
        .await
        .map_err(|e| format!("Failed to list units: {e}"))
}

#[tauri::command]
pub async fn create_unit(
    unit: NewUnit,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Unit, String> {
    state
        .unit_service()
        .create(unit)
        .await
        .map_err(|e| format!("Failed to create unit: {e}"))
}

#[tauri::command]
pub async fn create_unit_valuation(
    valuation: NewUnitValuation,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<UnitValuation, String> {
    state
        .unit_service()
        .create_valuation(valuation)
        .await
        .map_err(|e| format!("Failed to create unit valuation: {e}"))
}

#[tauri::command]
pub async fn list_unit_valuations(
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<UnitValuation>, String> {
    state
        .unit_service()
        .list_all_valuations()
        .await
        .map_err(|e| format!("Failed to list unit valuations: {e}"))
}

#[tauri::command]
pub async fn list_spending_schedules(
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<SpendingSchedule>, String> {
    state
        .spending_schedule_service()
        .list()
        .await
        .map_err(|e| format!("Failed to list spending schedules: {e}"))
}

#[tauri::command]
pub async fn create_spending_schedule(
    schedule: NewSpendingSchedule,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingSchedule, String> {
    state
        .spending_schedule_service()
        .create(schedule)
        .await
        .map_err(|e| format!("Failed to create spending schedule: {e}"))
}

#[tauri::command]
pub async fn list_schedule_occurrences(
    schedule_id: Option<String>,
    through: Option<NaiveDate>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<SpendingScheduleOccurrence>, String> {
    state
        .spending_schedule_service()
        .list_occurrences(schedule_id.as_deref(), through)
        .await
        .map_err(|e| format!("Failed to list schedule occurrences: {e}"))
}

#[tauri::command]
pub async fn materialize_schedule_occurrences(
    through: NaiveDate,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<SpendingScheduleOccurrence>, String> {
    state
        .spending_schedule_service()
        .materialize_until(through)
        .await
        .map_err(|e| format!("Failed to materialize schedule occurrences: {e}"))
}

#[tauri::command]
pub async fn generate_schedule_occurrence(
    id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingScheduleOccurrence, String> {
    state
        .spending_schedule_service()
        .generate_occurrence(&id)
        .await
        .map_err(|e| format!("Failed to generate schedule occurrence: {e}"))
}

#[tauri::command]
pub async fn skip_schedule_occurrence(
    id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingScheduleOccurrence, String> {
    state
        .spending_schedule_service()
        .skip_occurrence(&id)
        .await
        .map_err(|e| format!("Failed to skip schedule occurrence: {e}"))
}

#[tauri::command]
pub async fn set_spending_schedule_status(
    id: String,
    status: SpendingScheduleStatus,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingSchedule, String> {
    state
        .spending_schedule_service()
        .set_status(&id, status)
        .await
        .map_err(|e| format!("Failed to update spending schedule: {e}"))
}

#[tauri::command]
pub async fn link_schedule_occurrence(
    id: String,
    record_id: String,
    overridden: bool,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingScheduleOccurrence, String> {
    state
        .spending_schedule_service()
        .link_existing_record(&id, &record_id, overridden)
        .await
        .map_err(|e| format!("Failed to link schedule occurrence: {e}"))
}

#[tauri::command]
pub async fn replace_spending_schedule_from(
    id: String,
    effective_date: NaiveDate,
    successor: NewSpendingSchedule,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingSchedule, String> {
    state
        .spending_schedule_service()
        .replace_from(&id, effective_date, successor)
        .await
        .map_err(|e| format!("Failed to replace spending schedule: {e}"))
}

#[tauri::command]
pub async fn list_spending_labels(
    include_archived: Option<bool>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<SpendingLabel>, String> {
    state
        .spending_label_service()
        .list(include_archived.unwrap_or(false))
        .await
        .map_err(|e| format!("Failed to list spending labels: {e}"))
}

#[tauri::command]
pub async fn create_spending_label(
    label: NewSpendingLabel,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingLabel, String> {
    state
        .spending_label_service()
        .create(label)
        .await
        .map_err(|e| format!("Failed to create spending label: {e}"))
}

#[tauri::command]
pub async fn get_spending_labels_for_activities(
    activity_ids: Vec<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<HashMap<String, Vec<SpendingLabel>>, String> {
    state
        .spending_label_service()
        .list_for_activities(&activity_ids)
        .await
        .map_err(|e| format!("Failed to get spending labels for activities: {e}"))
}

#[tauri::command]
pub async fn assign_spending_label(
    activity_id: String,
    label_id: String,
    source: SpendingLabelAssignmentSource,
    confidence: Option<f64>,
    review_state: SpendingLabelReviewState,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingActivityLabel, String> {
    state
        .spending_label_service()
        .assign(activity_id, label_id, source, confidence, review_state)
        .await
        .map_err(|e| format!("Failed to assign spending label: {e}"))
}

#[tauri::command]
pub async fn unassign_spending_label(
    activity_id: String,
    label_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<(), String> {
    state
        .spending_label_service()
        .unassign(&activity_id, &label_id)
        .await
        .map_err(|e| format!("Failed to unassign spending label: {e}"))
}

#[tauri::command]
pub async fn get_spending_record(
    id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Option<SpendingRecordDetail>, String> {
    state
        .spending_record_service()
        .get(&id)
        .await
        .map_err(|e| format!("Failed to get spending record: {e}"))
}

#[tauri::command]
pub async fn create_spending_record(
    record: NewSpendingRecord,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingRecordDetail, String> {
    state
        .spending_record_service()
        .create(record)
        .await
        .map_err(|e| format!("Failed to create spending record: {e}"))
}

#[tauri::command]
pub async fn update_spending_record(
    id: String,
    update: UpdateSpendingRecord,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingRecordDetail, String> {
    state
        .spending_record_service()
        .update(id, update)
        .await
        .map_err(|e| format!("Failed to update spending record: {e}"))
}

#[tauri::command]
pub async fn create_spending_merchant(
    canonical_name: String,
    default_category_id: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingMerchant, String> {
    state
        .spending_record_service()
        .create_merchant(canonical_name, default_category_id)
        .await
        .map_err(|e| format!("Failed to create spending merchant: {e}"))
}

#[tauri::command]
pub async fn list_spending_merchants(
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<SpendingMerchant>, String> {
    state
        .spending_record_service()
        .list_merchants()
        .await
        .map_err(|e| format!("Failed to list spending merchants: {e}"))
}

#[tauri::command]
pub async fn add_spending_merchant_alias(
    merchant_id: String,
    alias: String,
    source: SpendingRecordMetadataSource,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingMerchantAlias, String> {
    state
        .spending_record_service()
        .add_merchant_alias(merchant_id, alias, source)
        .await
        .map_err(|e| format!("Failed to add spending merchant alias: {e}"))
}

#[tauri::command]
pub async fn set_spending_record_merchant(
    record_id: String,
    merchant_id: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingRecordDetail, String> {
    state
        .spending_record_service()
        .set_merchant(record_id, merchant_id)
        .await
        .map_err(|e| format!("Failed to set spending record merchant: {e}"))
}

#[tauri::command]
pub async fn list_spending_record_links(
    record_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<SpendingRecordLink>, String> {
    state
        .spending_record_service()
        .list_links(&record_id)
        .await
        .map_err(|e| format!("Failed to list spending record links: {e}"))
}

#[tauri::command]
pub async fn create_spending_record_link(
    from_record_id: String,
    to_record_id: String,
    relationship_type: SpendingRecordLinkType,
    source: SpendingRecordMetadataSource,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingRecordLink, String> {
    state
        .spending_record_service()
        .create_link(from_record_id, to_record_id, relationship_type, source)
        .await
        .map_err(|e| format!("Failed to create spending record link: {e}"))
}

#[tauri::command]
pub async fn delete_spending_record_link(
    id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<(), String> {
    state
        .spending_record_service()
        .delete_link(&id)
        .await
        .map_err(|e| format!("Failed to delete spending record link: {e}"))
}

/// Fire-and-forget auto-categorize for direct (user-initiated) triggers:
/// settings changes that broaden the spending scope, and rule mutations that
/// could re-classify existing uncategorized activities. `only_uncategorized=true`
/// preserves any manual / rule / ai / history assignments already in place.
///
/// Errors are logged, never propagated — the originating command (e.g. saving
/// settings) succeeds independently of the background categorize.
fn spawn_auto_categorize(rules_service: Arc<CategorizationRulesService>, account_ids: Vec<String>) {
    if account_ids.is_empty() {
        return;
    }
    tauri::async_runtime::spawn(async move {
        match rules_service
            .rerun_all(&account_ids, /* only_uncategorized */ true)
            .await
        {
            Ok(count) if count > 0 => {
                info!("Auto-categorization wrote {} assignment(s)", count);
            }
            Ok(_) => {}
            Err(e) => warn!("Auto-categorization failed: {}", e),
        }
    });
}

/// Convenience wrapper: load the opted-in spending account list and fan out
/// an auto-categorize pass. Used by rule mutations / preset imports where the
/// scope is "every spending account, not just one diff". No-op if spending is
/// disabled or no accounts are opted in.
async fn spawn_auto_categorize_for_opted_in_accounts(state: &State<'_, Arc<ServiceContext>>) {
    let settings = match state.spending_settings_service().get().await {
        Ok(s) => s,
        Err(e) => {
            warn!(
                "Skipping auto-categorization after rule change: failed to load spending settings: {}",
                e
            );
            return;
        }
    };
    if !settings.enabled {
        return;
    }
    spawn_auto_categorize(state.categorization_rules_service(), settings.account_ids);
}

async fn spending_enabled(state: &State<'_, Arc<ServiceContext>>) -> Result<bool, String> {
    state
        .spending_settings_service()
        .get()
        .await
        .map(|settings| settings.enabled)
        .map_err(|e| format!("Failed to load spending settings: {}", e))
}

#[tauri::command]
pub async fn get_spending_settings(
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingSettings, String> {
    debug!("Fetching spending settings...");
    state
        .spending_settings_service()
        .get()
        .await
        .map_err(|e| format!("Failed to load spending settings: {}", e))
}

#[tauri::command]
pub async fn update_spending_settings(
    update: SpendingSettingsUpdate,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingSettings, String> {
    debug!("Updating spending settings...");
    let settings_service = state.spending_settings_service();
    let (before, after) = settings_service
        .update_with_previous(update)
        .await
        .map_err(|e| format!("Failed to update spending settings: {}", e))?;

    // Newly-added accounts need a first-time categorize. Toggling `enabled`
    // from false → true unfreezes the existing opted-in list, so we re-scan
    // all of it (cheap: rerun_all + only_uncategorized=true is idempotent).
    let just_enabled = !before.enabled && after.enabled;
    let to_categorize: Vec<String> = if just_enabled {
        after.account_ids.clone()
    } else if after.enabled {
        let before_set: std::collections::HashSet<&String> = before.account_ids.iter().collect();
        after
            .account_ids
            .iter()
            .filter(|id| !before_set.contains(id))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    spawn_auto_categorize(state.categorization_rules_service(), to_categorize);
    Ok(after)
}

#[tauri::command]
pub async fn list_cash_activities(
    filter: Option<CashActivityFilter>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<CashActivity>, String> {
    debug!("Listing cash activities...");
    if !spending_enabled(&state).await? {
        return Ok(Vec::new());
    }
    state
        .cash_activity_service()
        .list(filter.unwrap_or_default())
        .await
        .map_err(|e| format!("Failed to list cash activities: {}", e))
}

#[tauri::command]
pub async fn search_cash_activities(
    request: Option<CashActivitySearchRequest>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<CashActivitySearchResponse, String> {
    debug!("Searching cash activities...");
    if !spending_enabled(&state).await? {
        return Ok(CashActivitySearchResponse {
            items: Vec::new(),
            transactions: Vec::new(),
            total_count: 0,
            transaction_count: 0,
            activity_count: 0,
        });
    }
    state
        .cash_activity_service()
        .search(request.unwrap_or_default())
        .await
        .map_err(|e| format!("Failed to search cash activities: {}", e))
}

#[tauri::command]
pub async fn set_activity_event(
    activity_id: String,
    event_id: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Activity, String> {
    state
        .cash_activity_service()
        .set_event(&activity_id, event_id)
        .await
        .map_err(|e| format!("Failed to set activity event: {}", e))
}

#[tauri::command]
pub async fn get_activity_assignments(
    activity_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<ActivityTaxonomyAssignment>, String> {
    state
        .cash_activity_service()
        .list_assignments(&activity_id)
        .await
        .map_err(|e| format!("Failed to load activity assignments: {}", e))
}

#[tauri::command]
pub async fn assign_activity_category(
    activity_id: String,
    taxonomy_id: String,
    category_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<ActivityTaxonomyAssignment, String> {
    state
        .cash_activity_service()
        .assign_category(&activity_id, &taxonomy_id, &category_id)
        .await
        .map_err(|e| format!("Failed to assign activity category: {}", e))
}

#[tauri::command]
pub async fn unassign_activity_category(
    activity_id: String,
    taxonomy_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<(), String> {
    state
        .cash_activity_service()
        .unassign_category(&activity_id, &taxonomy_id)
        .await
        .map_err(|e| format!("Failed to clear activity category: {}", e))
}

#[tauri::command]
pub async fn get_activity_splits(
    activity_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<ActivitySplit>, String> {
    state
        .cash_activity_service()
        .list_splits(&activity_id)
        .await
        .map_err(|e| format!("Failed to load activity splits: {}", e))
}

#[tauri::command]
pub async fn replace_activity_splits(
    activity_id: String,
    splits: Vec<NewActivitySplit>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<ActivitySplit>, String> {
    state
        .cash_activity_service()
        .replace_splits(&activity_id, splits)
        .await
        .map_err(|e| format!("Failed to replace activity splits: {}", e))
}

#[tauri::command]
pub async fn clear_activity_splits(
    activity_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<(), String> {
    state
        .cash_activity_service()
        .clear_splits(&activity_id)
        .await
        .map_err(|e| format!("Failed to clear activity splits: {}", e))
}

/// Atomic batch assign — used by bulk-categorize on the transactions page and
/// by the AI proposal widget. Each item replaces any existing single-select
/// assignment for its (activity_id, taxonomy_id) pair.
#[tauri::command]
pub async fn bulk_assign_categories(
    items: Vec<BulkCategoryAssignment>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<ActivityTaxonomyAssignment>, String> {
    if items.len() > MAX_BULK_CATEGORY_ASSIGNMENTS {
        return Err(format!(
            "At most {MAX_BULK_CATEGORY_ASSIGNMENTS} category assignments can be submitted at once"
        ));
    }
    state
        .cash_activity_service()
        .bulk_assign_categories(&items)
        .await
        .map_err(|e| format!("Failed to bulk assign categories: {}", e))
}

#[tauri::command]
pub async fn list_categorization_rules(
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<CategorizationRule>, String> {
    if !spending_enabled(&state).await? {
        return Ok(Vec::new());
    }
    state
        .categorization_rules_service()
        .list()
        .await
        .map_err(|e| format!("Failed to list rules: {}", e))
}

#[tauri::command]
pub async fn create_categorization_rule(
    rule: NewCategorizationRule,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<CategorizationRule, String> {
    let created = state
        .categorization_rules_service()
        .create(rule)
        .await
        .map_err(|e| format!("Failed to create rule: {}", e))?;
    spawn_auto_categorize_for_opted_in_accounts(&state).await;
    Ok(created)
}

#[tauri::command]
pub async fn update_categorization_rule(
    id: String,
    patch: UpdateCategorizationRule,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<CategorizationRule, String> {
    let updated = state
        .categorization_rules_service()
        .update(&id, patch)
        .await
        .map_err(|e| format!("Failed to update rule: {}", e))?;
    spawn_auto_categorize_for_opted_in_accounts(&state).await;
    Ok(updated)
}

#[tauri::command]
pub async fn delete_categorization_rule(
    id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<(), String> {
    state
        .categorization_rules_service()
        .delete(&id)
        .await
        .map_err(|e| format!("Failed to delete rule: {}", e))
}

#[tauri::command]
pub async fn rerun_categorization_rules(
    only_uncategorized: bool,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<usize, String> {
    let s = state
        .spending_settings_service()
        .get()
        .await
        .map_err(|e| format!("Failed to load spending settings: {}", e))?;
    if !s.enabled {
        return Ok(0);
    }
    state
        .categorization_rules_service()
        .rerun_all(&s.account_ids, only_uncategorized)
        .await
        .map_err(|e| format!("Failed to re-run rules: {}", e))
}

#[tauri::command]
pub async fn list_rule_presets(
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<RulePresetSummary>, String> {
    if !spending_enabled(&state).await? {
        return Ok(Vec::new());
    }
    state
        .categorization_rules_service()
        .list_presets()
        .await
        .map_err(|e| format!("Failed to list rule presets: {}", e))
}

#[tauri::command]
pub async fn import_rule_preset(
    preset_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<ImportPresetResult, String> {
    // Build the categoryKey → (taxonomy_id, category_id) resolver from the
    // activity-scope taxonomies (spending_categories + income_sources).
    let taxonomies = state
        .taxonomy_service()
        .get_taxonomies_with_categories()
        .map_err(|e| format!("Failed to load taxonomies: {}", e))?;

    let mut resolver: std::collections::HashMap<String, (String, String)> =
        std::collections::HashMap::new();
    for entry in taxonomies.iter().filter(|t| t.taxonomy.scope == "activity") {
        for cat in &entry.categories {
            resolver.insert(cat.key.clone(), (entry.taxonomy.id.clone(), cat.id.clone()));
        }
    }

    let result = state
        .categorization_rules_service()
        .import_preset(&preset_id, &resolver)
        .await
        .map_err(|e| format!("Failed to import rule preset: {}", e))?;
    spawn_auto_categorize_for_opted_in_accounts(&state).await;
    Ok(result)
}

#[tauri::command]
pub async fn remove_rule_preset(
    preset_id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<RemovePresetResult, String> {
    state
        .categorization_rules_service()
        .remove_preset(&preset_id)
        .await
        .map_err(|e| format!("Failed to remove rule preset: {}", e))
}

#[tauri::command]
pub async fn list_event_types(
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<EventType>, String> {
    if !spending_enabled(&state).await? {
        return Ok(Vec::new());
    }
    state
        .events_service()
        .list_types()
        .await
        .map_err(|e| format!("Failed to list event types: {}", e))
}

#[tauri::command]
pub async fn create_event_type(
    new_type: NewEventType,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<EventType, String> {
    state
        .events_service()
        .create_type(new_type)
        .await
        .map_err(|e| format!("Failed to create event type: {}", e))
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEventType {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_color")]
    pub color: Option<Option<String>>,
}

fn deserialize_optional_color<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[tauri::command]
pub async fn update_event_type(
    id: String,
    patch: UpdateEventType,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<EventType, String> {
    state
        .events_service()
        .update_type(&id, patch.name, patch.color)
        .await
        .map_err(|e| format!("Failed to update event type: {}", e))
}

#[tauri::command]
pub async fn delete_event_type(
    id: String,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<(), String> {
    state
        .events_service()
        .delete_type(&id)
        .await
        .map_err(|e| format!("Failed to delete event type: {}", e))
}

#[tauri::command]
pub async fn list_events(state: State<'_, Arc<ServiceContext>>) -> Result<Vec<Event>, String> {
    if !spending_enabled(&state).await? {
        return Ok(Vec::new());
    }
    state
        .events_service()
        .list_events()
        .await
        .map_err(|e| format!("Failed to list events: {}", e))
}

#[tauri::command]
pub async fn create_event(
    event: NewEvent,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Event, String> {
    state
        .events_service()
        .create_event(event)
        .await
        .map_err(|e| format!("Failed to create event: {}", e))
}

#[tauri::command]
pub async fn update_event(
    id: String,
    patch: UpdateEvent,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Event, String> {
    state
        .events_service()
        .update_event(&id, patch)
        .await
        .map_err(|e| format!("Failed to update event: {}", e))
}

#[tauri::command]
pub async fn delete_event(id: String, state: State<'_, Arc<ServiceContext>>) -> Result<(), String> {
    state
        .events_service()
        .delete_event(&id)
        .await
        .map_err(|e| format!("Failed to delete event: {}", e))
}

#[tauri::command]
pub async fn get_budget(
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .get(period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to load budget: {}", e))
}

#[tauri::command]
pub async fn upsert_budget_target(
    target: NewBudgetTarget,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .upsert_target(target, period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to save budget target: {}", e))
}

#[tauri::command]
pub async fn delete_budget_target(
    id: String,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .delete_target(&id, period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to delete budget target: {}", e))
}

#[tauri::command]
pub async fn upsert_budget_rollover_setting(
    setting: NewBudgetRolloverSetting,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .upsert_rollover_setting(setting, period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to save budget rollover setting: {}", e))
}

#[tauri::command]
pub async fn delete_budget_rollover_setting(
    id: String,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .delete_rollover_setting(&id, period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to delete budget rollover setting: {}", e))
}

#[tauri::command]
pub async fn create_budget_group(
    group: NewBudgetGroup,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .create_group(group, period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to create budget group: {}", e))
}

#[tauri::command]
pub async fn update_budget_group(
    id: String,
    patch: UpdateBudgetGroup,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .update_group(&id, patch, period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to update budget group: {}", e))
}

#[tauri::command]
pub async fn delete_budget_group(
    id: String,
    reassign_to_group_id: String,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .delete_group(
            &id,
            &reassign_to_group_id,
            period_key,
            &base_currency,
            &timezone,
        )
        .await
        .map_err(|e| format!("Failed to delete budget group: {}", e))
}

#[tauri::command]
pub async fn assign_category_to_group(
    category_id: String,
    group_id: String,
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .assign_category_to_group(category_id, group_id, period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to assign category to group: {}", e))
}

#[tauri::command]
pub async fn reset_budget_groups(
    period_key: Option<String>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .reset_groups(period_key, &base_currency, &timezone)
        .await
        .map_err(|e| format!("Failed to reset budget groups: {}", e))
}

#[tauri::command]
pub async fn copy_budget_targets(
    source_period_key: String,
    target_period_key: String,
    overwrite: bool,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<BudgetSnapshot, String> {
    let base_currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .budget_service()
        .copy_period_targets(
            &source_period_key,
            &target_period_key,
            overwrite,
            &base_currency,
            &timezone,
        )
        .await
        .map_err(|e| format!("Failed to copy budget targets: {}", e))
}

#[tauri::command]
pub async fn get_spending_report(
    request: ReportRequest,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<MonthlyReport, String> {
    let timezone = state.get_timezone();
    let base_currency = state.get_base_currency();
    state
        .spending_analytics_service()
        .monthly_report(request, &timezone, &base_currency)
        .await
        .map_err(|e| format!("Failed to compute spending report: {}", e))
}

#[tauri::command]
pub async fn query_semantic_spending(
    mut request: SpendingQueryRequest,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingQueryResponse, String> {
    if request.reporting_unit.trim().is_empty() {
        request.reporting_unit = state.get_base_currency();
    }
    if request.timezone.trim().is_empty() {
        request.timezone = state.get_timezone();
    }
    state
        .semantic_spending_service()
        .query(request)
        .await
        .map_err(|error| format!("Failed to query semantic spending: {error}"))
}

#[tauri::command]
pub async fn get_spending_insight(
    request: SpendingInsightRequest,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<SpendingInsight, String> {
    let currency = state.get_base_currency();
    let timezone = state.get_timezone();
    state
        .spending_insight_service()
        .compute(request, &currency, &timezone)
        .await
        .map_err(|e| format!("Failed to compute spending insight: {}", e))
}

#[cfg(test)]
mod transport_contract_tests {
    use super::*;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct RepresentativeSurfaceContract {
        unit: NewUnit,
        valuation: NewUnitValuation,
        label: NewSpendingLabel,
        schedule: NewSpendingSchedule,
        semantic_request: SpendingQueryRequest,
    }

    #[test]
    fn desktop_transport_accepts_representative_spending_record_contract() {
        let record: NewSpendingRecord = serde_json::from_str(include_str!(
            "../../../../crates/spending/tests/fixtures/representative-record-transport-v1.json"
        ))
        .expect("representative spending-record desktop contract");
        assert_eq!(
            record.id.as_deref(),
            Some("record-representative-composite")
        );
        assert_eq!(record.activities.len(), 2);
        assert_eq!(record.activities[0].role.as_str(), "payment");
        assert_eq!(record.activities[1].role.as_str(), "reward");
        assert_eq!(record.review_state.as_str(), "needs_review");
        assert_eq!(
            record.source_record_id.as_deref(),
            Some("source-composite-1")
        );
    }

    #[test]
    fn desktop_transport_accepts_units_labels_schedules_and_semantic_contracts() {
        let contract: RepresentativeSurfaceContract = serde_json::from_str(include_str!(
            "../../../../crates/spending/tests/fixtures/representative-spending-surface-v1.json"
        ))
        .expect("representative spending desktop surface contract");
        assert_eq!(contract.unit.code, "POINT");
        assert_eq!(contract.unit.decimal_places, 4);
        assert_eq!(contract.valuation.rate.to_string(), "0.01234567");
        assert_eq!(
            contract.label.source_record_id.as_deref(),
            Some("source-project-1")
        );
        assert_eq!(
            contract.schedule.template.activities[0].amount.to_string(),
            "1250.25"
        );
        assert_eq!(contract.schedule.timezone, "America/Vancouver");
        assert_eq!(contract.semantic_request.reporting_unit, "CAD");
        assert_eq!(contract.semantic_request.group_by.len(), 1);
    }
}

#[tauri::command]
pub async fn get_event_spending_summaries(
    request: Option<EventSummariesRequest>,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<EventSpendingSummary>, String> {
    let mut req = request.unwrap_or(EventSummariesRequest {
        start_date: None,
        end_date: None,
        currency: None,
    });
    if req.currency.is_none() {
        req.currency = Some(state.get_base_currency());
    }
    let timezone = state.get_timezone();
    state
        .spending_analytics_service()
        .event_spending_summaries(req, &timezone)
        .await
        .map_err(|e| format!("Failed to compute event spending summaries: {}", e))
}

#[tauri::command]
pub async fn get_label_spending_summaries(
    mut request: LabelSummariesRequest,
    state: State<'_, Arc<ServiceContext>>,
) -> Result<Vec<LabelSpendingSummary>, String> {
    if request.reporting_unit.is_none() {
        request.reporting_unit = Some(state.get_base_currency());
    }
    let timezone = state.get_timezone();
    state
        .spending_analytics_service()
        .label_spending_summaries(request, &timezone)
        .await
        .map_err(|e| format!("Failed to compute label spending summaries: {e}"))
}
