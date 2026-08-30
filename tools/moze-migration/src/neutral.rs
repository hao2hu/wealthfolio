use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NeutralBundle {
    version: u32,
    source_format: String,
    selection: Selection,
    #[serde(default)]
    accounts: Vec<Account>,
    #[serde(default)]
    units: Vec<SourceUnit>,
    #[serde(default)]
    records: Vec<Record>,
    #[serde(default)]
    relationship_edges: Vec<RelationshipEdge>,
    #[serde(default)]
    transfers: Vec<Transfer>,
    #[serde(default)]
    projects: Vec<Project>,
    #[serde(default)]
    classifications: Vec<Classification>,
    #[serde(default)]
    allocation_groups: Vec<AllocationGroup>,
    #[serde(default)]
    categories: Vec<Entity>,
    #[serde(default)]
    targets: Vec<Entity>,
    #[serde(default)]
    currency_conversions: Vec<CurrencyConversion>,
    #[serde(default)]
    periods: Vec<Period>,
    #[serde(default)]
    tags: Vec<Tag>,
    #[serde(default)]
    bonus_rewards: Vec<Entity>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Selection {
    mode: String,
    requested_seed_limit: usize,
    seed_record_count: usize,
    expanded_record_count: usize,
    maximum_expanded_records: usize,
    expansion_truncated: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entity {
    source_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SourceUnit {
    source_id: String,
    #[serde(default)]
    code: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    base_code: String,
    #[serde(default)]
    market: String,
    #[serde(default)]
    decimal_place: Option<i64>,
    #[serde(default)]
    decimal_place_type: Option<i64>,
    #[serde(default)]
    is_default: bool,
    #[serde(default)]
    is_online: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Account {
    source_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    group_id: String,
    #[serde(default)]
    group_name: String,
    #[serde(default)]
    main_unit_id: String,
    #[serde(default)]
    is_credit_account: bool,
    #[serde(default)]
    created_at: String,
    #[serde(default = "zero_decimal_string")]
    original_amount: String,
}

fn zero_decimal_string() -> String {
    "0".to_string()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Project {
    source_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    starts_at: String,
    #[serde(default)]
    ends_at: String,
    #[serde(default)]
    is_archived: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tag {
    source_id: String,
    #[serde(default)]
    related_id: String,
    #[serde(default)]
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Period {
    source_id: String,
    raw_type: i64,
    raw_unit: i64,
    times: i64,
    count: i64,
    #[serde(default)]
    start_date: String,
    #[serde(default)]
    days_raw: String,
    raw_day_adjustment_policy: i64,
    #[serde(default)]
    holiday_tag: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Classification {
    source_id: String,
    #[serde(default)]
    category_id: String,
    #[serde(default)]
    is_multiple_recorded: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AllocationGroup {
    source_id: String,
    record_id: String,
    expected_total: String,
    #[serde(default)]
    allocations: Vec<CategoryAllocation>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CategoryAllocation {
    source_id: String,
    category_id: String,
    amount: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    source_id: String,
    #[serde(default)]
    account_id: String,
    #[serde(default)]
    unit_id: String,
    #[serde(default)]
    project_id: String,
    #[serde(default)]
    classification_id: String,
    #[serde(default)]
    target_id: String,
    raw_type: i64,
    raw_event_type: i64,
    raw_happen_type: i64,
    #[serde(default)]
    is_transfer_in: bool,
    #[serde(default)]
    is_event: bool,
    price: String,
    fee: String,
    bonus: String,
    total: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    store: String,
    #[serde(default)]
    raw_date_string: String,
    #[serde(default)]
    occurred_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RelationshipEdge {
    source_record_id: String,
    raw_field: String,
    target_id: String,
    target_kind_evidence: String,
    target_included: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Transfer {
    source_id: String,
    out_record_id: String,
    in_record_id: String,
    exchange_rate: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurrencyConversion {
    source_id: String,
    base_unit_id: String,
    target_unit_id: String,
    exchange_rate: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReviewManifest {
    bundle_version: u32,
    source_format: String,
    selection: SelectionReview,
    entity_counts: BTreeMap<&'static str, usize>,
    raw_record_type_counts: BTreeMap<i64, usize>,
    raw_event_type_counts: BTreeMap<i64, usize>,
    raw_happen_type_counts: BTreeMap<i64, usize>,
    error_count: usize,
    warning_count: usize,
    errors: Vec<Issue>,
    warnings: Vec<Issue>,
    ready_for_mapping: bool,
    ready_for_import: bool,
    next_actions: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    enum_evidence: Option<EnumEvidence>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SelectionReview {
    mode: String,
    requested_seed_limit: usize,
    seed_record_count: usize,
    expanded_record_count: usize,
    maximum_expanded_records: usize,
    expansion_truncated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Issue {
    code: &'static str,
    entity_type: &'static str,
    source_id: String,
    field: String,
    detail: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct EnumEvidence {
    method: &'static str,
    csv_row_count: usize,
    neutral_record_count: usize,
    uniquely_matched_count: usize,
    economically_matched_fallback_count: usize,
    undated_csv_matched_count: usize,
    undated_csv_economic_matched_count: usize,
    ambiguous_neutral_count: usize,
    undated_csv_ambiguous_neutral_count: usize,
    unmatched_neutral_type_counts: BTreeMap<i64, usize>,
    crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>>,
    economic_fallback_crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>>,
    undated_csv_crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>>,
    undated_csv_economic_crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>>,
    conflicting_raw_types: Vec<i64>,
    caveat: &'static str,
}

#[derive(Debug, Deserialize)]
struct EvidenceCsvRow {
    #[serde(rename = "Account")]
    account: String,
    #[serde(rename = "Currency")]
    currency: String,
    #[serde(rename = "Type")]
    kind: String,
    #[serde(rename = "Price")]
    price: String,
    #[serde(rename = "Fee")]
    fee: String,
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Store")]
    store: String,
    #[serde(rename = "Date")]
    date: String,
    #[serde(rename = "Time")]
    time: String,
    #[serde(rename = "Note")]
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MappingConfig {
    version: u32,
    source_namespace: String,
    raw_types: BTreeMap<i64, RawTypeMapping>,
    #[serde(default)]
    category_mappings: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", tag = "mode")]
enum RawTypeMapping {
    Fixed {
        #[serde(rename = "activityType")]
        activity_type: String,
        #[serde(default)]
        subtype: String,
    },
    Transfer,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
struct ImportCsvRow {
    date: String,
    activity_type: String,
    amount: String,
    currency: String,
    fee: String,
    comment: String,
    subtype: String,
    source_system: String,
    source_record_id: String,
    transfer_group_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MappingAccountOutput {
    source_account_id: String,
    source_account_name: String,
    source_account_group_id: String,
    source_account_group_name: String,
    file: String,
    row_count: usize,
    units: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MappingManifest {
    mapping_version: u32,
    source_namespace: String,
    source_record_count: usize,
    emitted_row_count: usize,
    opening_balance_row_count: usize,
    skipped_event_definition_count: usize,
    skipped_unmapped_type_counts: BTreeMap<i64, usize>,
    accounts: Vec<MappingAccountOutput>,
    relationship_follow_up_counts: BTreeMap<&'static str, usize>,
    ready_for_existing_import_preview: bool,
    existing_import_instructions: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FollowUpPlan {
    version: u32,
    source_system: String,
    unit_candidates: Vec<UnitCandidate>,
    valuation_candidates: Vec<ValuationCandidate>,
    record_link_candidates: Vec<RecordLinkCandidate>,
    labels: Vec<LabelPlan>,
    category_assignments: Vec<CategoryAssignmentPlan>,
    schedule_candidates: Vec<ScheduleCandidate>,
    unresolved_assignments: Vec<UnresolvedAssignment>,
    application_contract: ApplicationContract,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryAssignmentPlan {
    activity_source_record_id: String,
    source_classification_id: String,
    taxonomy_id: &'static str,
    category_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordLinkCandidate {
    source_record_id: String,
    target_source_record_id: String,
    raw_field: String,
    proposed_relationship_type: &'static str,
    source: &'static str,
    needs_review: bool,
    review_reasons: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UnitCandidate {
    source_record_id: String,
    code: String,
    name: Option<String>,
    symbol: Option<String>,
    base_code: Option<String>,
    market: Option<String>,
    raw_decimal_place: Option<i64>,
    raw_decimal_place_type: Option<i64>,
    is_default: bool,
    is_online: bool,
    proposed_kind: Option<&'static str>,
    proposed_decimal_places: Option<u8>,
    proposed_valuation_unit_code: Option<String>,
    proposed_include_in_net_worth: Option<bool>,
    needs_review: bool,
    review_reasons: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ValuationCandidate {
    source_record_id: String,
    from_unit_code: String,
    to_unit_code: String,
    rate: String,
    effective_at: Option<String>,
    source: &'static str,
    needs_review: bool,
    review_reasons: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LabelPlan {
    source_kind: &'static str,
    source_record_id: String,
    name: String,
    description: Option<String>,
    starts_on: Option<String>,
    ends_on: Option<String>,
    archived: bool,
    activity_source_record_ids: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScheduleCandidate {
    source_record_id: String,
    name: String,
    account_source_id: String,
    unit_id: String,
    amount: String,
    occurred_at: String,
    period: PeriodEvidence,
    needs_review: bool,
    review_reasons: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PeriodEvidence {
    raw_type: i64,
    raw_unit: i64,
    times: i64,
    count: i64,
    start_date: String,
    days_raw: String,
    raw_day_adjustment_policy: i64,
    holiday_tag: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UnresolvedAssignment {
    source_kind: &'static str,
    source_id: String,
    related_id: String,
    reason: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplicationContract {
    update_spending_settings: &'static str,
    create_unit: &'static str,
    create_unit_valuation: &'static str,
    create_record_link: &'static str,
    create_label: &'static str,
    assign_label: &'static str,
    assign_category: &'static str,
    create_schedule: &'static str,
    activity_resolution: &'static str,
    commit_policy: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PreImportReview {
    version: u32,
    source_system: String,
    source_record_count: usize,
    emitted_transaction_row_count: usize,
    planned_account_count: usize,
    planned_unit_count: usize,
    planned_valuation_count: usize,
    planned_record_link_count: usize,
    planned_label_count: usize,
    planned_label_assignment_count: usize,
    planned_category_assignment_count: usize,
    recurring_schedule_candidate_count: usize,
    skipped_event_definition_count: usize,
    skipped_unmapped_type_counts: BTreeMap<i64, usize>,
    unresolved_relationship_count: usize,
    failed_entity_count: usize,
    entity_summary: PreCommitEntitySummary,
    ready_for_existing_import_preview: bool,
    ready_for_relationship_commit: bool,
    required_confirmations: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PreCommitEntitySummary {
    imported: usize,
    matched: usize,
    planned: usize,
    skipped: usize,
    unsupported: usize,
    ambiguous: usize,
    failed: usize,
    matched_pending_existing_preview: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReconciliationInput {
    version: u32,
    source_system: String,
    account_imports: Vec<AccountImportReconciliation>,
    entity_outcomes: BTreeMap<String, EntityReconciliation>,
    source_skipped_count: usize,
    source_unsupported_count: usize,
    source_ambiguous_count: usize,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountImportReconciliation {
    source_account_id: String,
    file: String,
    expected_row_count: usize,
    import_run_id: Option<String>,
    result: Option<ActivityImportOutcome>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ActivityImportOutcome {
    total: usize,
    imported: usize,
    skipped: usize,
    duplicates: usize,
    success: bool,
    error_message: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EntityReconciliation {
    expected: usize,
    outcome: Option<EntityOutcome>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EntityOutcome {
    imported: usize,
    matched: usize,
    skipped: usize,
    failed: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReconciliationReport {
    version: u32,
    source_system: String,
    complete: bool,
    ready_for_final_commit: bool,
    account_imports: Vec<AccountImportReport>,
    entity_outcomes: BTreeMap<String, EntityReconciliation>,
    summary: FinalEntitySummary,
    validation_errors: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountImportReport {
    source_account_id: String,
    file: String,
    expected_row_count: usize,
    import_run_id: Option<String>,
    imported: usize,
    skipped: usize,
    duplicates: usize,
    failed: usize,
    complete: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FinalEntitySummary {
    imported: usize,
    matched: usize,
    skipped: usize,
    unsupported: usize,
    ambiguous: usize,
    failed: usize,
}

pub fn validate_to_directory(
    input: &Path,
    output: &Path,
    evidence_csv: Option<&Path>,
    mapping: Option<&Path>,
) -> Result<()> {
    if output.exists()
        && output
            .read_dir()
            .with_context(|| format!("failed to inspect {}", output.display()))?
            .next()
            .is_some()
    {
        bail!(
            "output directory {} is not empty; choose a new directory",
            output.display()
        );
    }
    let bytes = fs::read(input).with_context(|| format!("failed to read {}", input.display()))?;
    let bundle: NeutralBundle = serde_json::from_slice(&bytes)
        .with_context(|| format!("invalid neutral bundle {}", input.display()))?;
    let enum_evidence = evidence_csv
        .map(|path| build_enum_evidence(&bundle, path))
        .transpose()?;
    let review = validate(&bundle, enum_evidence);
    fs::create_dir_all(output)?;
    fs::write(
        output.join("neutral-review.json"),
        serde_json::to_vec_pretty(&review)?,
    )?;
    if let Some(mapping_path) = mapping {
        if !review.ready_for_mapping {
            bail!(
                "neutral bundle has structural errors; review neutral-review.json before mapping"
            );
        }
        write_import_mapping(&bundle, mapping_path, output)?;
    }
    Ok(())
}

pub fn reconcile_to_directory(input: &Path, output: &Path) -> Result<()> {
    if output.exists()
        && output
            .read_dir()
            .with_context(|| format!("failed to inspect {}", output.display()))?
            .next()
            .is_some()
    {
        bail!(
            "output directory {} is not empty; choose a new directory",
            output.display()
        );
    }
    let bytes = fs::read(input).with_context(|| format!("failed to read {}", input.display()))?;
    let input: ReconciliationInput = serde_json::from_slice(&bytes)
        .with_context(|| format!("invalid reconciliation input {}", input.display()))?;
    if input.version != 1 {
        bail!(
            "unsupported reconciliation version {}; expected 1",
            input.version
        );
    }

    let mut validation_errors = Vec::new();
    let mut account_reports = Vec::new();
    let mut imported = 0usize;
    let mut matched = 0usize;
    let mut skipped = input.source_skipped_count;
    let mut failed = 0usize;

    for account in input.account_imports {
        let mut report = AccountImportReport {
            source_account_id: account.source_account_id.clone(),
            file: account.file.clone(),
            expected_row_count: account.expected_row_count,
            import_run_id: account.import_run_id.clone(),
            imported: 0,
            skipped: 0,
            duplicates: 0,
            failed: 0,
            complete: false,
        };
        let Some(result) = account.result else {
            validation_errors.push(format!("{} has no existing-import result", account.file));
            account_reports.push(report);
            continue;
        };
        if result.total != account.expected_row_count {
            validation_errors.push(format!(
                "{} result total {} does not match expected row count {}",
                account.file, result.total, account.expected_row_count
            ));
        }
        if result.duplicates > result.skipped {
            validation_errors.push(format!(
                "{} duplicate count exceeds skipped count",
                account.file
            ));
        }
        let accounted = result.imported.saturating_add(result.skipped);
        if accounted > result.total {
            validation_errors.push(format!(
                "{} imported plus skipped exceeds total",
                account.file
            ));
        }
        if !result.success && result.imported > 0 {
            validation_errors.push(format!(
                "{} reports inserted rows from a failed transactional import",
                account.file
            ));
        }
        if !result.success
            && result
                .error_message
                .as_deref()
                .is_none_or(|message| message.trim().is_empty())
        {
            validation_errors.push(format!("{} failed without an error message", account.file));
        }
        if result.success && accounted != result.total {
            validation_errors.push(format!(
                "{} successful result does not account for every row",
                account.file
            ));
        }
        let account_failed = if result.success {
            result.total.saturating_sub(accounted)
        } else {
            result.total.saturating_sub(result.skipped)
        };
        report.imported = result.imported;
        report.skipped = result.skipped;
        report.duplicates = result.duplicates;
        report.failed = account_failed;
        report.complete = if result.success {
            accounted == result.total
        } else {
            result.imported == 0
        };
        imported += result.imported;
        skipped += result.skipped;
        failed += account_failed;
        account_reports.push(report);
    }

    for (name, reconciliation) in &input.entity_outcomes {
        let Some(outcome) = &reconciliation.outcome else {
            validation_errors.push(format!("{name} has no reviewed outcome"));
            continue;
        };
        let accounted = outcome.imported + outcome.matched + outcome.skipped + outcome.failed;
        if accounted != reconciliation.expected {
            validation_errors.push(format!(
                "{name} outcome count {accounted} does not match expected count {}",
                reconciliation.expected
            ));
        }
        imported += outcome.imported;
        matched += outcome.matched;
        skipped += outcome.skipped;
        failed += outcome.failed;
    }

    let complete = validation_errors.is_empty();
    let report = ReconciliationReport {
        version: 1,
        source_system: input.source_system,
        complete,
        ready_for_final_commit: complete && failed == 0,
        account_imports: account_reports,
        entity_outcomes: input.entity_outcomes,
        summary: FinalEntitySummary {
            imported,
            matched,
            skipped,
            unsupported: input.source_unsupported_count,
            ambiguous: input.source_ambiguous_count,
            failed,
        },
        validation_errors,
    };
    fs::create_dir_all(output)?;
    fs::write(
        output.join("reconciliation-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}

fn validate(bundle: &NeutralBundle, enum_evidence: Option<EnumEvidence>) -> ReviewManifest {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    if bundle.version != 1 {
        errors.push(issue(
            "unsupported_bundle_version",
            "bundle",
            bundle.version.to_string(),
            "version",
            "Only neutral bundle version 1 is supported.",
        ));
    }
    if bundle.source_format != "moze_realm" {
        errors.push(issue(
            "unsupported_source_format",
            "bundle",
            bundle.source_format.clone(),
            "sourceFormat",
            "Expected moze_realm; source formats are not inferred.",
        ));
    }
    if bundle.selection.expansion_truncated {
        warnings.push(issue(
            "relationship_expansion_truncated",
            "selection",
            "representative",
            "expansionTruncated",
            "Increase the extractor seed limit only after reviewing this representative bundle.",
        ));
    }

    let account_ids = unique_ids(
        "account",
        bundle.accounts.iter().map(|v| &v.source_id),
        &mut errors,
    );
    let unit_ids = unique_ids(
        "unit",
        bundle.units.iter().map(|v| &v.source_id),
        &mut errors,
    );
    let record_ids = unique_ids(
        "record",
        bundle.records.iter().map(|v| &v.source_id),
        &mut errors,
    );
    let project_ids = unique_ids(
        "project",
        bundle.projects.iter().map(|v| &v.source_id),
        &mut errors,
    );
    let classification_ids = unique_ids(
        "classification",
        bundle.classifications.iter().map(|v| &v.source_id),
        &mut errors,
    );
    let category_ids = unique_ids(
        "category",
        bundle.categories.iter().map(|v| &v.source_id),
        &mut errors,
    );
    unique_ids(
        "allocationGroup",
        bundle.allocation_groups.iter().map(|v| &v.source_id),
        &mut errors,
    );
    let target_ids = unique_ids(
        "target",
        bundle.targets.iter().map(|v| &v.source_id),
        &mut errors,
    );
    let transfer_ids = unique_ids(
        "transfer",
        bundle.transfers.iter().map(|v| &v.source_id),
        &mut errors,
    );
    unique_ids(
        "currencyConversion",
        bundle
            .currency_conversions
            .iter()
            .map(|value| &value.source_id),
        &mut errors,
    );
    unique_ids(
        "period",
        bundle.periods.iter().map(|value| &value.source_id),
        &mut errors,
    );
    unique_ids(
        "tag",
        bundle.tags.iter().map(|value| &value.source_id),
        &mut errors,
    );
    unique_ids(
        "bonusReward",
        bundle.bonus_rewards.iter().map(|value| &value.source_id),
        &mut errors,
    );

    for account in &bundle.accounts {
        require_reference(
            "account",
            &account.source_id,
            "mainUnitId",
            &account.main_unit_id,
            &unit_ids,
            &mut errors,
        );
        if let Some(original_amount) = parse_decimal(
            "account",
            &account.source_id,
            "originalAmount",
            &account.original_amount,
            &mut errors,
        ) {
            if !original_amount.is_zero()
                && chrono::DateTime::parse_from_rfc3339(account.created_at.trim()).is_err()
            {
                errors.push(issue(
                    "invalid_opening_balance_date",
                    "account",
                    &account.source_id,
                    "createdAt",
                    "A non-zero opening balance requires a valid RFC 3339 account creation date.",
                ));
            }
        }
    }
    for classification in &bundle.classifications {
        optional_reference(
            "classification",
            &classification.source_id,
            "categoryId",
            &classification.category_id,
            &category_ids,
            &mut errors,
        );
        if classification.is_multiple_recorded {
            warnings.push(issue(
                "allocation_mapping_required",
                "classification",
                &classification.source_id,
                "isMultipleRecorded",
                "The Realm marks this as multi-recorded. Derive and validate target allocation sums before import.",
            ));
        }
    }
    for group in &bundle.allocation_groups {
        require_reference(
            "allocationGroup",
            &group.source_id,
            "recordId",
            &group.record_id,
            &record_ids,
            &mut errors,
        );
        if group.allocations.is_empty() {
            errors.push(issue(
                "empty_allocation_group",
                "allocationGroup",
                &group.source_id,
                "allocations",
                "At least one explicit category allocation is required.",
            ));
            continue;
        }
        let expected = parse_decimal(
            "allocationGroup",
            &group.source_id,
            "expectedTotal",
            &group.expected_total,
            &mut errors,
        );
        let mut allocation_ids = HashSet::new();
        let mut total = Decimal::ZERO;
        let mut complete = expected.is_some_and(|value| value >= Decimal::ZERO);
        if expected.is_some_and(|value| value < Decimal::ZERO) {
            errors.push(issue(
                "negative_allocation_total",
                "allocationGroup",
                &group.source_id,
                "expectedTotal",
                "The expected allocation total cannot be negative.",
            ));
        }
        for allocation in &group.allocations {
            if allocation.source_id.trim().is_empty()
                || !allocation_ids.insert(allocation.source_id.clone())
            {
                errors.push(issue(
                    "duplicate_or_empty_source_id",
                    "categoryAllocation",
                    &allocation.source_id,
                    "sourceId",
                    "Allocation source IDs must be non-empty and unique within their group.",
                ));
            }
            require_reference(
                "categoryAllocation",
                &allocation.source_id,
                "categoryId",
                &allocation.category_id,
                &category_ids,
                &mut errors,
            );
            match parse_decimal(
                "categoryAllocation",
                &allocation.source_id,
                "amount",
                &allocation.amount,
                &mut errors,
            ) {
                Some(amount) if amount >= Decimal::ZERO => total += amount,
                Some(_) => {
                    complete = false;
                    errors.push(issue(
                        "negative_allocation_amount",
                        "categoryAllocation",
                        &allocation.source_id,
                        "amount",
                        "Category allocation amounts cannot be negative.",
                    ));
                }
                None => complete = false,
            }
        }
        if complete && expected.is_some_and(|expected| total != expected) {
            errors.push(issue(
                "allocation_sum_mismatch",
                "allocationGroup",
                &group.source_id,
                "allocations",
                format!(
                    "Allocation sum {total} does not equal expected total {}.",
                    group.expected_total
                ),
            ));
        }
    }
    for record in &bundle.records {
        require_reference(
            "record",
            &record.source_id,
            "accountId",
            &record.account_id,
            &account_ids,
            &mut errors,
        );
        require_reference(
            "record",
            &record.source_id,
            "unitId",
            &record.unit_id,
            &unit_ids,
            &mut errors,
        );
        optional_reference(
            "record",
            &record.source_id,
            "projectId",
            &record.project_id,
            &project_ids,
            &mut errors,
        );
        optional_reference(
            "record",
            &record.source_id,
            "classificationId",
            &record.classification_id,
            &classification_ids,
            &mut errors,
        );
        optional_reference(
            "record",
            &record.source_id,
            "targetId",
            &record.target_id,
            &target_ids,
            &mut errors,
        );
        for (field, value) in [
            ("price", &record.price),
            ("fee", &record.fee),
            ("bonus", &record.bonus),
            ("total", &record.total),
        ] {
            validate_decimal("record", &record.source_id, field, value, &mut errors);
        }
    }
    for transfer in &bundle.transfers {
        require_reference(
            "transfer",
            &transfer.source_id,
            "outRecordId",
            &transfer.out_record_id,
            &record_ids,
            &mut errors,
        );
        require_reference(
            "transfer",
            &transfer.source_id,
            "inRecordId",
            &transfer.in_record_id,
            &record_ids,
            &mut errors,
        );
        validate_decimal(
            "transfer",
            &transfer.source_id,
            "exchangeRate",
            &transfer.exchange_rate,
            &mut errors,
        );
    }
    for conversion in &bundle.currency_conversions {
        require_reference(
            "currencyConversion",
            &conversion.source_id,
            "baseUnitId",
            &conversion.base_unit_id,
            &unit_ids,
            &mut errors,
        );
        require_reference(
            "currencyConversion",
            &conversion.source_id,
            "targetUnitId",
            &conversion.target_unit_id,
            &unit_ids,
            &mut errors,
        );
        let rate = parse_decimal(
            "currencyConversion",
            &conversion.source_id,
            "exchangeRate",
            &conversion.exchange_rate,
            &mut errors,
        );
        if rate.is_some_and(|rate| rate <= Decimal::ZERO) {
            errors.push(issue(
                "non_positive_conversion_rate",
                "currencyConversion",
                &conversion.source_id,
                "exchangeRate",
                "A unit valuation rate must be greater than zero.",
            ));
        }
        if !conversion.base_unit_id.is_empty()
            && conversion.base_unit_id == conversion.target_unit_id
        {
            errors.push(issue(
                "self_referential_conversion",
                "currencyConversion",
                &conversion.source_id,
                "targetUnitId",
                "A unit valuation must use different source and target units.",
            ));
        }
    }
    for edge in &bundle.relationship_edges {
        require_reference(
            "relationshipEdge",
            &edge.source_record_id,
            "sourceRecordId",
            &edge.source_record_id,
            &record_ids,
            &mut errors,
        );
        match edge.target_kind_evidence.as_str() {
            "record" if edge.target_included => require_reference(
                "relationshipEdge",
                &edge.source_record_id,
                &edge.raw_field,
                &edge.target_id,
                &record_ids,
                &mut errors,
            ),
            "record" => warnings.push(issue(
                "relationship_target_not_selected",
                "relationshipEdge",
                &edge.source_record_id,
                &edge.raw_field,
                "The target exists in the source Realm but is outside this representative bundle.",
            )),
            "transfer" if !transfer_ids.contains(&edge.target_id) => warnings.push(issue(
                "transfer_edge_not_selected",
                "relationshipEdge",
                &edge.source_record_id,
                &edge.raw_field,
                "The referenced transfer is outside this representative bundle.",
            )),
            "unknown" => warnings.push(issue(
                "unresolved_raw_reference",
                "relationshipEdge",
                &edge.source_record_id,
                &edge.raw_field,
                "The identifier is preserved, but its target kind needs mapping evidence.",
            )),
            _ => {}
        }
    }

    let raw_record_type_counts = enum_counts(bundle.records.iter().map(|record| record.raw_type));
    let raw_event_type_counts =
        enum_counts(bundle.records.iter().map(|record| record.raw_event_type));
    let raw_happen_type_counts =
        enum_counts(bundle.records.iter().map(|record| record.raw_happen_type));
    let entity_counts = BTreeMap::from([
        ("accounts", bundle.accounts.len()),
        ("units", bundle.units.len()),
        ("records", bundle.records.len()),
        ("relationshipEdges", bundle.relationship_edges.len()),
        ("transfers", bundle.transfers.len()),
        ("projects", bundle.projects.len()),
        ("classifications", bundle.classifications.len()),
        ("allocationGroups", bundle.allocation_groups.len()),
        ("categories", bundle.categories.len()),
        ("targets", bundle.targets.len()),
        ("currencyConversions", bundle.currency_conversions.len()),
        ("periods", bundle.periods.len()),
        ("tags", bundle.tags.len()),
        ("bonusRewards", bundle.bonus_rewards.len()),
    ]);
    let ready_for_mapping = errors.is_empty();
    let error_count = errors.len();
    let warning_count = warnings.len();
    ReviewManifest {
        bundle_version: bundle.version,
        source_format: bundle.source_format.clone(),
        selection: SelectionReview {
            mode: bundle.selection.mode.clone(),
            requested_seed_limit: bundle.selection.requested_seed_limit,
            seed_record_count: bundle.selection.seed_record_count,
            expanded_record_count: bundle.selection.expanded_record_count,
            maximum_expanded_records: bundle.selection.maximum_expanded_records,
            expansion_truncated: bundle.selection.expansion_truncated,
        },
        entity_counts,
        raw_record_type_counts,
        raw_event_type_counts,
        raw_happen_type_counts,
        error_count,
        warning_count,
        errors,
        warnings,
        ready_for_mapping,
        ready_for_import: false,
        next_actions: vec![
            "Review raw enum distributions and establish mappings from documented or independently verified evidence.",
            "Resolve every unknown relationship target kind; do not infer semantics from field names.",
            "Map the validated bundle to generic Wealthfolio import CSV plus a relationship follow-up plan.",
            "Preview through Wealthfolio's existing Activity import workflow before any commit.",
        ],
        enum_evidence,
    }
}

fn write_import_mapping(bundle: &NeutralBundle, mapping_path: &Path, output: &Path) -> Result<()> {
    let bytes = fs::read(mapping_path)
        .with_context(|| format!("failed to read mapping {}", mapping_path.display()))?;
    let mapping: MappingConfig = serde_json::from_slice(&bytes)
        .with_context(|| format!("invalid mapping {}", mapping_path.display()))?;
    if mapping.version != 1 {
        bail!(
            "unsupported mapping version {}; expected 1",
            mapping.version
        );
    }
    let source_namespace = mapping.source_namespace.trim().to_ascii_uppercase();
    if source_namespace.is_empty()
        || source_namespace == "CSV"
        || !source_namespace
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
    {
        bail!("sourceNamespace must be a non-empty source name using letters, numbers, '_' or '-'");
    }
    validate_mapping_types(&mapping.raw_types)?;

    let accounts: HashMap<&str, &Account> = bundle
        .accounts
        .iter()
        .map(|account| (account.source_id.as_str(), account))
        .collect();
    let mut transfer_groups = HashMap::new();
    for transfer in &bundle.transfers {
        for record_id in [&transfer.out_record_id, &transfer.in_record_id] {
            if transfer_groups
                .insert(record_id.as_str(), transfer.source_id.as_str())
                .is_some()
            {
                bail!("record {record_id} belongs to more than one transfer entity");
            }
        }
    }

    let mut skipped_event_definition_count = 0;
    let mut skipped_unmapped_type_counts = BTreeMap::new();
    let mut by_account: BTreeMap<&str, Vec<ImportCsvRow>> = BTreeMap::new();
    let mut opening_balance_row_count = 0;
    for account in &bundle.accounts {
        let original_amount = account
            .original_amount
            .trim()
            .parse::<Decimal>()
            .with_context(|| format!("account {} has invalid originalAmount", account.source_id))?;
        if original_amount.is_zero() {
            continue;
        }
        chrono::DateTime::parse_from_rfc3339(account.created_at.trim()).with_context(|| {
            format!(
                "account {} has invalid createdAt timestamp",
                account.source_id
            )
        })?;
        let activity_type = if account.is_credit_account == original_amount.is_sign_negative() {
            "DEPOSIT"
        } else {
            "WITHDRAWAL"
        };
        let source_record_id = format!("opening-balance:{}", account.source_id);
        by_account
            .entry(account.source_id.as_str())
            .or_default()
            .push(ImportCsvRow {
                date: account.created_at.clone(),
                activity_type: activity_type.to_string(),
                amount: normalized_import_decimal(&account.original_amount),
                currency: account.main_unit_id.trim().to_ascii_uppercase(),
                fee: String::new(),
                comment: format!(
                    "Opening balance imported from source account; review account type and effective date. | Source key: {source_record_id}"
                ),
                subtype: "OPENING_BALANCE".to_string(),
                source_system: source_namespace.clone(),
                source_record_id,
                transfer_group_id: String::new(),
            });
        opening_balance_row_count += 1;
    }
    for record in &bundle.records {
        if record.is_event {
            skipped_event_definition_count += 1;
            continue;
        }
        let Some(type_mapping) = mapping.raw_types.get(&record.raw_type) else {
            *skipped_unmapped_type_counts
                .entry(record.raw_type)
                .or_default() += 1;
            continue;
        };
        let account = accounts
            .get(record.account_id.as_str())
            .with_context(|| format!("record {} has no included account", record.source_id))?;
        if record.occurred_at.trim().is_empty() {
            bail!("record {} has no occurredAt timestamp", record.source_id);
        }
        chrono::DateTime::parse_from_rfc3339(record.occurred_at.trim()).with_context(|| {
            format!(
                "record {} has invalid occurredAt timestamp {}",
                record.source_id, record.occurred_at
            )
        })?;
        let (activity_type, subtype, transfer_group_id) = match type_mapping {
            RawTypeMapping::Fixed {
                activity_type,
                subtype,
            } => (activity_type.clone(), subtype.clone(), String::new()),
            RawTypeMapping::Transfer => {
                let group = transfer_groups
                    .get(record.source_id.as_str())
                    .with_context(|| {
                        format!(
                            "transfer record {} is not linked by an included transfer entity",
                            record.source_id
                        )
                    })?;
                (
                    if record.is_transfer_in {
                        "TRANSFER_IN"
                    } else {
                        "TRANSFER_OUT"
                    }
                    .to_string(),
                    String::new(),
                    (*group).to_string(),
                )
            }
        };
        let mut comment_parts = [&record.name, &record.store, &record.description]
            .into_iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>();
        comment_parts.push(format!("Source key: {}", record.source_id));
        by_account
            .entry(account.source_id.as_str())
            .or_default()
            .push(ImportCsvRow {
                date: record.occurred_at.clone(),
                activity_type,
                amount: normalized_import_decimal(&record.price),
                currency: record.unit_id.trim().to_ascii_uppercase(),
                fee: normalized_import_decimal(&record.fee),
                comment: comment_parts.join(" | "),
                subtype,
                source_system: source_namespace.clone(),
                source_record_id: record.source_id.clone(),
                transfer_group_id,
            });
    }

    let mut account_outputs = Vec::new();
    let mut emitted_row_count = 0;
    for (index, (account_id, rows)) in by_account.into_iter().enumerate() {
        let account = accounts[account_id];
        let file = format!("account-{:03}.csv", index + 1);
        let mut writer = csv::Writer::from_path(output.join(&file))?;
        let mut units = HashSet::new();
        for row in &rows {
            units.insert(row.currency.clone());
            writer.serialize(row)?;
        }
        writer.flush()?;
        let mut units = units.into_iter().collect::<Vec<_>>();
        units.sort();
        emitted_row_count += rows.len();
        account_outputs.push(MappingAccountOutput {
            source_account_id: account.source_id.clone(),
            source_account_name: account.name.clone(),
            source_account_group_id: account.group_id.clone(),
            source_account_group_name: account.group_name.clone(),
            file,
            row_count: rows.len(),
            units,
        });
    }

    let relationship_follow_up_counts = BTreeMap::from([
        ("relationshipEdges", bundle.relationship_edges.len()),
        ("projects", bundle.projects.len()),
        ("classifications", bundle.classifications.len()),
        ("tags", bundle.tags.len()),
    ]);
    let manifest = MappingManifest {
        mapping_version: mapping.version,
        source_namespace,
        source_record_count: bundle.records.len(),
        emitted_row_count,
        opening_balance_row_count,
        skipped_event_definition_count,
        skipped_unmapped_type_counts,
        accounts: account_outputs,
        relationship_follow_up_counts,
        ready_for_existing_import_preview: emitted_row_count > 0,
        existing_import_instructions: vec![
            "Create or match each account listed in this manifest.",
            "Enable Spending and add every imported CASH/CREDIT_CARD account through the existing Spending settings contract.",
            "Register every custom unit and valuation before importing its CSV rows.",
            "Open the existing account Activity CSV import workflow and select the corresponding account-NNN.csv file.",
            "Confirm Date, ActivityType, Amount, Currency, Fee, Comment, Subtype, SourceSystem, SourceRecordId, and TransferGroupId mappings in preview.",
            "Import the same representative files twice and confirm the second preview marks every row as a duplicate.",
            "Do not import skipped records or relationship follow-ups until their separate mappings are reviewed.",
        ],
    };
    fs::write(
        output.join("mapping-manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    let follow_up_plan = build_follow_up_plan(bundle, &mapping)?;
    fs::write(
        output.join("follow-up-plan.json"),
        serde_json::to_vec_pretty(&follow_up_plan)?,
    )?;
    let skipped_unmapped_count = manifest
        .skipped_unmapped_type_counts
        .values()
        .sum::<usize>();
    let planned_follow_up_count = follow_up_plan.unit_candidates.len()
        + follow_up_plan.valuation_candidates.len()
        + follow_up_plan.record_link_candidates.len()
        + follow_up_plan.labels.len()
        + follow_up_plan
            .labels
            .iter()
            .map(|label| label.activity_source_record_ids.len())
            .sum::<usize>()
        + follow_up_plan.category_assignments.len()
        + follow_up_plan.schedule_candidates.len();
    let pre_import_review = PreImportReview {
        version: 1,
        source_system: follow_up_plan.source_system.clone(),
        source_record_count: manifest.source_record_count,
        emitted_transaction_row_count: manifest.emitted_row_count,
        planned_account_count: manifest.accounts.len(),
        planned_unit_count: follow_up_plan.unit_candidates.len(),
        planned_valuation_count: follow_up_plan.valuation_candidates.len(),
        planned_record_link_count: follow_up_plan.record_link_candidates.len(),
        planned_label_count: follow_up_plan.labels.len(),
        planned_label_assignment_count: follow_up_plan
            .labels
            .iter()
            .map(|label| label.activity_source_record_ids.len())
            .sum(),
        planned_category_assignment_count: follow_up_plan.category_assignments.len(),
        recurring_schedule_candidate_count: follow_up_plan.schedule_candidates.len(),
        skipped_event_definition_count: manifest.skipped_event_definition_count,
        skipped_unmapped_type_counts: manifest.skipped_unmapped_type_counts.clone(),
        unresolved_relationship_count: follow_up_plan.unresolved_assignments.len(),
        failed_entity_count: 0,
        entity_summary: PreCommitEntitySummary {
            imported: 0,
            matched: 0,
            planned: manifest.emitted_row_count + planned_follow_up_count,
            skipped: manifest.skipped_event_definition_count + skipped_unmapped_count,
            unsupported: skipped_unmapped_count,
            ambiguous: follow_up_plan.unresolved_assignments.len(),
            failed: 0,
            matched_pending_existing_preview: true,
        },
        ready_for_existing_import_preview: manifest.ready_for_existing_import_preview,
        ready_for_relationship_commit: false,
        required_confirmations: vec![
            "Confirm each source-to-destination account match in Wealthfolio.",
            "Confirm timezone handling and preview every generated CSV through the existing Activity importer.",
            "Re-import the representative CSVs and confirm stable source identities are reported as duplicates.",
            "Resolve every follow-up-plan review reason and unresolved assignment before applying units, valuations, labels, or schedules.",
        ],
    };
    fs::write(
        output.join("pre-import-review.json"),
        serde_json::to_vec_pretty(&pre_import_review)?,
    )?;
    let reconciliation_template = ReconciliationInput {
        version: 1,
        source_system: pre_import_review.source_system.clone(),
        account_imports: manifest
            .accounts
            .iter()
            .map(|account| AccountImportReconciliation {
                source_account_id: account.source_account_id.clone(),
                file: account.file.clone(),
                expected_row_count: account.row_count,
                import_run_id: None,
                result: None,
            })
            .collect(),
        entity_outcomes: BTreeMap::from([
            (
                "accounts".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.planned_account_count,
                    outcome: None,
                },
            ),
            (
                "units".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.planned_unit_count,
                    outcome: None,
                },
            ),
            (
                "valuations".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.planned_valuation_count,
                    outcome: None,
                },
            ),
            (
                "recordLinks".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.planned_record_link_count,
                    outcome: None,
                },
            ),
            (
                "labels".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.planned_label_count,
                    outcome: None,
                },
            ),
            (
                "labelAssignments".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.planned_label_assignment_count,
                    outcome: None,
                },
            ),
            (
                "categoryAssignments".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.planned_category_assignment_count,
                    outcome: None,
                },
            ),
            (
                "schedules".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.recurring_schedule_candidate_count,
                    outcome: None,
                },
            ),
            (
                "ambiguousRelationships".to_string(),
                EntityReconciliation {
                    expected: pre_import_review.unresolved_relationship_count,
                    outcome: None,
                },
            ),
        ]),
        source_skipped_count: pre_import_review.entity_summary.skipped,
        source_unsupported_count: pre_import_review.entity_summary.unsupported,
        source_ambiguous_count: pre_import_review.entity_summary.ambiguous,
    };
    fs::write(
        output.join("reconciliation-input-template.json"),
        serde_json::to_vec_pretty(&reconciliation_template)?,
    )?;
    Ok(())
}

fn build_follow_up_plan(bundle: &NeutralBundle, mapping: &MappingConfig) -> Result<FollowUpPlan> {
    let source_system = format!(
        "CSV:{}",
        mapping.source_namespace.trim().to_ascii_uppercase()
    );
    let record_ids = bundle
        .records
        .iter()
        .map(|record| record.source_id.as_str())
        .collect::<HashSet<_>>();
    let mut labels = Vec::new();
    let mut unresolved_assignments = Vec::new();

    let mut category_assignments = bundle
        .records
        .iter()
        .filter(|record| !record.is_event && mapping.raw_types.contains_key(&record.raw_type))
        .filter_map(|record| {
            let category_id = mapping.category_mappings.get(&record.classification_id)?;
            Some(CategoryAssignmentPlan {
                activity_source_record_id: record.source_id.clone(),
                source_classification_id: record.classification_id.clone(),
                taxonomy_id: "spending_categories",
                category_id: category_id.clone(),
            })
        })
        .collect::<Vec<_>>();
    category_assignments.sort_by(|left, right| {
        left.activity_source_record_id
            .cmp(&right.activity_source_record_id)
    });

    let mut record_link_candidates = Vec::new();
    for edge in &bundle.relationship_edges {
        if edge.target_kind_evidence == "record" && edge.target_included {
            if edge.raw_field.eq_ignore_ascii_case("refundID") {
                record_link_candidates.push(RecordLinkCandidate {
                    source_record_id: edge.source_record_id.clone(),
                    target_source_record_id: edge.target_id.clone(),
                    raw_field: edge.raw_field.clone(),
                    proposed_relationship_type: "refund_of",
                    source: "import",
                    needs_review: true,
                    review_reasons: vec![
                        "Confirm refund direction against the source records before creating the link.",
                        "Resolve both imported Activities to their canonical SpendingRecord IDs by stable source identity.",
                    ],
                });
            } else {
                unresolved_assignments.push(UnresolvedAssignment {
                    source_kind: "recordRelationship",
                    source_id: edge.source_record_id.clone(),
                    related_id: edge.target_id.clone(),
                    reason: "Included record relationship has no reviewed Wealthfolio link-type mapping.",
                });
            }
        } else if edge.target_kind_evidence == "unknown" {
            unresolved_assignments.push(UnresolvedAssignment {
                source_kind: "recordRelationship",
                source_id: edge.source_record_id.clone(),
                related_id: edge.target_id.clone(),
                reason: "Relationship target kind is unknown and cannot be committed safely.",
            });
        } else if edge.target_kind_evidence == "record" && !edge.target_included {
            unresolved_assignments.push(UnresolvedAssignment {
                source_kind: "recordRelationship",
                source_id: edge.source_record_id.clone(),
                related_id: edge.target_id.clone(),
                reason: "Relationship target record is outside the representative selection.",
            });
        }
    }
    record_link_candidates.sort_by(|left, right| {
        left.source_record_id
            .cmp(&right.source_record_id)
            .then_with(|| {
                left.target_source_record_id
                    .cmp(&right.target_source_record_id)
            })
    });

    let mut unit_candidates = bundle
        .units
        .iter()
        .map(|unit| UnitCandidate {
            source_record_id: unit.source_id.clone(),
            code: if unit.code.trim().is_empty() {
                unit.source_id.trim().to_ascii_uppercase()
            } else {
                unit.code.trim().to_ascii_uppercase()
            },
            name: nonempty(&unit.name),
            symbol: nonempty(&unit.symbol),
            base_code: nonempty(&unit.base_code).map(|value| value.to_ascii_uppercase()),
            market: nonempty(&unit.market),
            raw_decimal_place: unit.decimal_place,
            raw_decimal_place_type: unit.decimal_place_type,
            is_default: unit.is_default,
            is_online: unit.is_online,
            proposed_kind: None,
            proposed_decimal_places: None,
            proposed_valuation_unit_code: None,
            proposed_include_in_net_worth: None,
            needs_review: true,
            review_reasons: vec![
                "Match built-in fiat units by code; create only units that do not already exist.",
                "Classify unfamiliar units as custom_currency or reward from user-confirmed source meaning.",
                "Confirm display precision; raw Moze decimal enums are preserved but not interpreted.",
                "Confirm valuation target and net-worth inclusion before creating a custom unit.",
            ],
        })
        .collect::<Vec<_>>();
    unit_candidates.sort_by(|left, right| left.source_record_id.cmp(&right.source_record_id));

    let record_dates = bundle
        .records
        .iter()
        .filter_map(|record| {
            nonempty(&record.occurred_at)
                .map(|occurred_at| (record.source_id.as_str(), occurred_at))
        })
        .collect::<HashMap<_, _>>();
    let mut valuation_candidates = bundle
        .currency_conversions
        .iter()
        .map(|conversion| {
            let effective_at = record_dates.get(conversion.source_id.as_str()).cloned();
            let mut review_reasons = vec![
                "Create or match both units before submitting the valuation through Wealthfolio's existing API.",
            ];
            if effective_at.is_none() {
                review_reasons.push(
                    "Supply an effectiveAt timestamp when the conversion is not attached to a dated source record.",
                );
            }
            ValuationCandidate {
                source_record_id: conversion.source_id.clone(),
                // Moze stores how many base units one target unit buys. The
                // Wealthfolio contract stores from * rate = to, so the source
                // endpoints must be reversed. Representative transfer amounts
                // independently confirm this convention.
                from_unit_code: conversion.target_unit_id.trim().to_ascii_uppercase(),
                to_unit_code: conversion.base_unit_id.trim().to_ascii_uppercase(),
                rate: conversion.exchange_rate.trim().to_string(),
                effective_at,
                source: "import",
                needs_review: true,
                review_reasons,
            }
        })
        .collect::<Vec<_>>();
    valuation_candidates.sort_by(|left, right| left.source_record_id.cmp(&right.source_record_id));

    for project in &bundle.projects {
        let name = project.name.trim();
        if name.is_empty() {
            unresolved_assignments.push(UnresolvedAssignment {
                source_kind: "project",
                source_id: project.source_id.clone(),
                related_id: String::new(),
                reason: "Project has no name and cannot become a reviewable label.",
            });
            continue;
        }
        let mut activity_source_record_ids = bundle
            .records
            .iter()
            .filter(|record| record.project_id == project.source_id && !record.is_event)
            .map(|record| record.source_id.clone())
            .collect::<Vec<_>>();
        activity_source_record_ids.sort();
        labels.push(LabelPlan {
            source_kind: "project",
            source_record_id: project.source_id.clone(),
            name: name.to_string(),
            description: nonempty(&project.description),
            starts_on: optional_source_date(&project.starts_at, "project", &project.source_id)?,
            ends_on: optional_source_date(&project.ends_at, "project", &project.source_id)?,
            archived: project.is_archived,
            activity_source_record_ids,
        });
    }

    let mut tags_by_text: BTreeMap<String, Vec<&Tag>> = BTreeMap::new();
    for tag in &bundle.tags {
        let key = normalized_text(&tag.text);
        if key.is_empty() {
            unresolved_assignments.push(UnresolvedAssignment {
                source_kind: "tag",
                source_id: tag.source_id.clone(),
                related_id: tag.related_id.clone(),
                reason: "Tag has no text and cannot become a label.",
            });
            continue;
        }
        tags_by_text.entry(key).or_default().push(tag);
    }
    for (normalized, tags) in tags_by_text {
        let mut activity_source_record_ids = Vec::new();
        for tag in &tags {
            if record_ids.contains(tag.related_id.as_str()) {
                activity_source_record_ids.push(tag.related_id.clone());
            } else {
                unresolved_assignments.push(UnresolvedAssignment {
                    source_kind: "tag",
                    source_id: tag.source_id.clone(),
                    related_id: tag.related_id.clone(),
                    reason: "Tag relatedId is not an included record ID; preserve it for relationship review.",
                });
            }
        }
        activity_source_record_ids.sort();
        activity_source_record_ids.dedup();
        labels.push(LabelPlan {
            source_kind: "tag",
            source_record_id: format!("tag-text:{}", sha256_prefix(&normalized, 24)),
            name: tags[0].text.trim().to_string(),
            description: None,
            starts_on: None,
            ends_on: None,
            archived: false,
            activity_source_record_ids,
        });
    }
    labels.sort_by(|left, right| {
        left.source_kind
            .cmp(right.source_kind)
            .then_with(|| left.source_record_id.cmp(&right.source_record_id))
    });

    let periods: HashMap<&str, &Period> = bundle
        .periods
        .iter()
        .map(|period| (period.source_id.as_str(), period))
        .collect();
    let mut schedule_candidates = Vec::new();
    for record in bundle.records.iter().filter(|record| record.is_event) {
        let Some(period) = periods.get(record.source_id.as_str()) else {
            unresolved_assignments.push(UnresolvedAssignment {
                source_kind: "schedule",
                source_id: record.source_id.clone(),
                related_id: String::new(),
                reason: "Event definition has no included period entity.",
            });
            continue;
        };
        schedule_candidates.push(ScheduleCandidate {
            source_record_id: record.source_id.clone(),
            name: if record.name.trim().is_empty() {
                record.source_id.clone()
            } else {
                record.name.trim().to_string()
            },
            account_source_id: record.account_id.clone(),
            unit_id: record.unit_id.clone(),
            amount: normalized_import_decimal(&record.price),
            occurred_at: record.occurred_at.clone(),
            period: PeriodEvidence {
                raw_type: period.raw_type,
                raw_unit: period.raw_unit,
                times: period.times,
                count: period.count,
                start_date: period.start_date.clone(),
                days_raw: period.days_raw.clone(),
                raw_day_adjustment_policy: period.raw_day_adjustment_policy,
                holiday_tag: period.holiday_tag.clone(),
            },
            needs_review: true,
            review_reasons: vec![
                "Map raw recurrence enums to daily/weekly/monthly/yearly using reviewed evidence.",
                "Confirm the source timezone and destination account before creating the schedule.",
                "Confirm whether historical generated records should link to occurrences.",
            ],
        });
    }
    schedule_candidates.sort_by(|left, right| left.source_record_id.cmp(&right.source_record_id));

    Ok(FollowUpPlan {
        version: 1,
        source_system,
        unit_candidates,
        valuation_candidates,
        record_link_candidates,
        labels,
        category_assignments,
        schedule_candidates,
        unresolved_assignments,
        application_contract: ApplicationContract {
            update_spending_settings: "PUT /api/v1/spending/settings with enabled=true and the complete reviewed CASH/CREDIT_CARD account ID set",
            create_unit: "POST /api/v1/spending/units with the existing NewUnit contract after matching built-in units and resolving every review reason",
            create_unit_valuation: "POST /api/v1/spending/unit-valuations with the existing NewUnitValuation contract after confirming direction and effectiveAt",
            create_record_link: "POST /api/v1/spending/record-links with the existing typed link contract after resolving both canonical record IDs and every review reason",
            create_label: "POST /api/v1/spending/labels with the existing NewSpendingLabel contract",
            assign_label: "POST /api/v1/spending/activities/{activity_id}/labels after resolving Activity by sourceSystem + sourceRecordId + destination account",
            assign_category: "POST /api/v1/spending/assignments/bulk after resolving each Activity by sourceSystem + sourceRecordId; use taxonomyId=spending_categories",
            create_schedule: "POST /api/v1/spending/schedules with the existing NewSpendingSchedule contract only after every review reason is resolved",
            activity_resolution: "Resolve imported Activities by stable source identity; never by amount/date/description fingerprints",
            commit_policy: "This file is a review plan. The mapper performs no API calls and no database writes.",
        },
    })
}

fn nonempty(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn optional_source_date(value: &str, entity: &str, source_id: &str) -> Result<Option<String>> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    let date = chrono::DateTime::parse_from_rfc3339(value)
        .with_context(|| format!("{entity} {source_id} has invalid source date {value}"))?
        .date_naive();
    Ok(Some(date.to_string()))
}

fn sha256_prefix(value: &str, characters: usize) -> String {
    let digest = Sha256::digest(value.as_bytes());
    let mut encoded = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut encoded, "{byte:02x}").expect("writing to String cannot fail");
    }
    encoded.truncate(characters);
    encoded
}

fn validate_mapping_types(raw_types: &BTreeMap<i64, RawTypeMapping>) -> Result<()> {
    const ALLOWED_TYPES: &[&str] = &[
        "BUY",
        "SELL",
        "DIVIDEND",
        "INTEREST",
        "DEPOSIT",
        "WITHDRAWAL",
        "TRANSFER_IN",
        "TRANSFER_OUT",
        "FEE",
        "TAX",
        "CREDIT",
    ];
    for (raw_type, mapping) in raw_types {
        if let RawTypeMapping::Fixed { activity_type, .. } = mapping {
            if !ALLOWED_TYPES.contains(&activity_type.as_str()) {
                bail!("raw type {raw_type} has unsupported activityType {activity_type}");
            }
            if matches!(activity_type.as_str(), "TRANSFER_IN" | "TRANSFER_OUT") {
                bail!(
                    "raw type {raw_type} must use transfer mode so both legs share TransferGroupId"
                );
            }
        }
    }
    Ok(())
}

fn normalized_import_decimal(value: &str) -> String {
    value.trim().trim_start_matches('-').replace(',', "")
}

fn build_enum_evidence(bundle: &NeutralBundle, csv_path: &Path) -> Result<EnumEvidence> {
    let account_names: BTreeMap<&str, &str> = bundle
        .accounts
        .iter()
        .map(|account| (account.source_id.as_str(), account.name.as_str()))
        .collect();
    let mut realm_by_fingerprint: BTreeMap<String, Vec<&Record>> = BTreeMap::new();
    let mut realm_by_economic_fingerprint: BTreeMap<String, Vec<&Record>> = BTreeMap::new();
    let mut realm_by_dateless_fingerprint: BTreeMap<String, Vec<&Record>> = BTreeMap::new();
    let mut realm_by_dateless_economic_fingerprint: BTreeMap<String, Vec<&Record>> =
        BTreeMap::new();
    for record in &bundle.records {
        let Some(timestamp) = realm_minute(&record.raw_date_string) else {
            continue;
        };
        let Some(account_name) = account_names.get(record.account_id.as_str()) else {
            continue;
        };
        let key = fingerprint(
            account_name,
            &record.unit_id,
            &timestamp,
            &record.price,
            &record.fee,
            &record.name,
            &record.store,
            &record.description,
        );
        realm_by_fingerprint.entry(key).or_default().push(record);
        realm_by_economic_fingerprint
            .entry(economic_fingerprint(
                account_name,
                &record.unit_id,
                &timestamp,
                &record.price,
                &record.fee,
            ))
            .or_default()
            .push(record);
        realm_by_dateless_fingerprint
            .entry(dateless_fingerprint(
                account_name,
                &record.unit_id,
                &record.price,
                &record.fee,
                &record.name,
                &record.store,
                &record.description,
            ))
            .or_default()
            .push(record);
        realm_by_dateless_economic_fingerprint
            .entry(dateless_economic_fingerprint(
                account_name,
                &record.unit_id,
                &record.price,
                &record.fee,
            ))
            .or_default()
            .push(record);
    }

    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(csv_path)
        .with_context(|| format!("failed to read evidence CSV {}", csv_path.display()))?;
    let mut csv_by_fingerprint: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut csv_by_economic_fingerprint: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut undated_csv_by_fingerprint: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut undated_csv_by_economic_fingerprint: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut csv_row_count = 0;
    for result in reader.deserialize::<EvidenceCsvRow>() {
        let row = result.context("invalid evidence CSV row")?;
        csv_row_count += 1;
        if row.date.trim().is_empty() {
            undated_csv_by_fingerprint
                .entry(dateless_fingerprint(
                    &row.account,
                    &row.currency,
                    &row.price,
                    &row.fee,
                    &row.name,
                    &row.store,
                    &row.note,
                ))
                .or_default()
                .push(row.kind.clone());
            undated_csv_by_economic_fingerprint
                .entry(dateless_economic_fingerprint(
                    &row.account,
                    &row.currency,
                    &row.price,
                    &row.fee,
                ))
                .or_default()
                .push(row.kind.clone());
        }
        let Some(timestamp) = csv_minute(&row.date, &row.time) else {
            continue;
        };
        let key = fingerprint(
            &row.account,
            &row.currency,
            &timestamp,
            &row.price,
            &row.fee,
            &row.name,
            &row.store,
            &row.note,
        );
        csv_by_fingerprint
            .entry(key)
            .or_default()
            .push(row.kind.clone());
        csv_by_economic_fingerprint
            .entry(economic_fingerprint(
                &row.account,
                &row.currency,
                &timestamp,
                &row.price,
                &row.fee,
            ))
            .or_default()
            .push(row.kind);
    }

    let mut crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>> = BTreeMap::new();
    let mut matched_record_ids = HashSet::new();
    let mut ambiguous_neutral_count = 0;
    for (key, records) in &realm_by_fingerprint {
        let Some(csv_rows) = csv_by_fingerprint.get(key) else {
            continue;
        };
        if records.len() == 1 && csv_rows.len() == 1 {
            let record = records[0];
            *crosswalk_counts
                .entry(record.raw_type)
                .or_default()
                .entry(csv_rows[0].clone())
                .or_default() += 1;
            matched_record_ids.insert(record.source_id.as_str());
        } else {
            ambiguous_neutral_count += records.len();
        }
    }
    let mut economic_fallback_crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>> =
        BTreeMap::new();
    let mut economically_matched_record_ids = HashSet::new();
    for (key, records) in &realm_by_economic_fingerprint {
        let Some(csv_rows) = csv_by_economic_fingerprint.get(key) else {
            continue;
        };
        if records.len() == 1
            && csv_rows.len() == 1
            && !matched_record_ids.contains(records[0].source_id.as_str())
        {
            let record = records[0];
            *economic_fallback_crosswalk_counts
                .entry(record.raw_type)
                .or_default()
                .entry(csv_rows[0].clone())
                .or_default() += 1;
            economically_matched_record_ids.insert(record.source_id.as_str());
        }
    }
    let mut undated_csv_crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>> = BTreeMap::new();
    let mut undated_csv_matched_record_ids = HashSet::new();
    let mut undated_csv_ambiguous_neutral_count = 0usize;
    for (key, records) in &realm_by_dateless_fingerprint {
        let Some(csv_rows) = undated_csv_by_fingerprint.get(key) else {
            continue;
        };
        let unmatched_records = records
            .iter()
            .filter(|record| {
                !matched_record_ids.contains(record.source_id.as_str())
                    && !economically_matched_record_ids.contains(record.source_id.as_str())
            })
            .copied()
            .collect::<Vec<_>>();
        if unmatched_records.len() == 1 && csv_rows.len() == 1 {
            let record = unmatched_records[0];
            *undated_csv_crosswalk_counts
                .entry(record.raw_type)
                .or_default()
                .entry(csv_rows[0].clone())
                .or_default() += 1;
            undated_csv_matched_record_ids.insert(record.source_id.as_str());
        } else {
            undated_csv_ambiguous_neutral_count += unmatched_records.len();
        }
    }
    let mut undated_csv_economic_crosswalk_counts: BTreeMap<i64, BTreeMap<String, usize>> =
        BTreeMap::new();
    let mut undated_csv_economic_matched_record_ids = HashSet::new();
    for (key, records) in &realm_by_dateless_economic_fingerprint {
        let Some(csv_rows) = undated_csv_by_economic_fingerprint.get(key) else {
            continue;
        };
        let unmatched_records = records
            .iter()
            .filter(|record| {
                !matched_record_ids.contains(record.source_id.as_str())
                    && !economically_matched_record_ids.contains(record.source_id.as_str())
                    && !undated_csv_matched_record_ids.contains(record.source_id.as_str())
            })
            .copied()
            .collect::<Vec<_>>();
        if unmatched_records.len() == 1 && csv_rows.len() == 1 {
            let record = unmatched_records[0];
            *undated_csv_economic_crosswalk_counts
                .entry(record.raw_type)
                .or_default()
                .entry(csv_rows[0].clone())
                .or_default() += 1;
            undated_csv_economic_matched_record_ids.insert(record.source_id.as_str());
        }
    }
    let mut unmatched_neutral_type_counts = BTreeMap::new();
    for record in &bundle.records {
        if !matched_record_ids.contains(record.source_id.as_str())
            && !economically_matched_record_ids.contains(record.source_id.as_str())
            && !undated_csv_matched_record_ids.contains(record.source_id.as_str())
            && !undated_csv_economic_matched_record_ids.contains(record.source_id.as_str())
        {
            *unmatched_neutral_type_counts
                .entry(record.raw_type)
                .or_default() += 1;
        }
    }
    let mut candidates_by_raw_type: BTreeMap<i64, HashSet<&str>> = BTreeMap::new();
    for crosswalk in [
        &crosswalk_counts,
        &economic_fallback_crosswalk_counts,
        &undated_csv_crosswalk_counts,
        &undated_csv_economic_crosswalk_counts,
    ] {
        for (raw_type, candidates) in crosswalk {
            candidates_by_raw_type
                .entry(*raw_type)
                .or_default()
                .extend(candidates.keys().map(String::as_str));
        }
    }
    let conflicting_raw_types = candidates_by_raw_type
        .into_iter()
        .filter_map(|(raw_type, candidates)| (candidates.len() > 1).then_some(raw_type))
        .collect();
    Ok(EnumEvidence {
        method: "unique exact fingerprint excluding source type and IDs",
        csv_row_count,
        neutral_record_count: bundle.records.len(),
        uniquely_matched_count: matched_record_ids.len(),
        economically_matched_fallback_count: economically_matched_record_ids.len(),
        undated_csv_matched_count: undated_csv_matched_record_ids.len(),
        undated_csv_economic_matched_count: undated_csv_economic_matched_record_ids.len(),
        ambiguous_neutral_count,
        undated_csv_ambiguous_neutral_count,
        unmatched_neutral_type_counts,
        crosswalk_counts,
        economic_fallback_crosswalk_counts,
        undated_csv_crosswalk_counts,
        undated_csv_economic_crosswalk_counts,
        conflicting_raw_types,
        caveat: "Fingerprint equality is mapping evidence only, never source identity or duplicate identity.",
    })
}

fn realm_minute(value: &str) -> Option<String> {
    NaiveDateTime::parse_from_str(value.trim(), "%Y.%m.%d-%H:%M:%S")
        .ok()
        .map(|value| value.format("%Y-%m-%dT%H:%M").to_string())
}

fn csv_minute(date: &str, time: &str) -> Option<String> {
    let date = NaiveDate::parse_from_str(date.trim(), "%m/%d/%Y").ok()?;
    let time = NaiveTime::parse_from_str(time.trim(), "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(time.trim(), "%H:%M:%S"))
        .ok()?;
    Some(date.and_time(time).format("%Y-%m-%dT%H:%M").to_string())
}

#[allow(clippy::too_many_arguments)]
fn fingerprint(
    account: &str,
    unit: &str,
    timestamp: &str,
    amount: &str,
    fee: &str,
    name: &str,
    store: &str,
    note: &str,
) -> String {
    [
        normalized_text(account),
        normalized_text(unit),
        timestamp.to_string(),
        canonical_decimal(amount),
        canonical_decimal(fee),
        normalized_text(name),
        normalized_text(store),
        normalized_text(note),
    ]
    .join("\u{1f}")
}

fn economic_fingerprint(
    account: &str,
    unit: &str,
    timestamp: &str,
    amount: &str,
    fee: &str,
) -> String {
    [
        normalized_text(account),
        normalized_text(unit),
        timestamp.to_string(),
        canonical_decimal(amount),
        canonical_decimal(fee),
    ]
    .join("\u{1f}")
}

#[allow(clippy::too_many_arguments)]
fn dateless_fingerprint(
    account: &str,
    unit: &str,
    amount: &str,
    fee: &str,
    name: &str,
    store: &str,
    note: &str,
) -> String {
    [
        normalized_text(account),
        normalized_text(unit),
        canonical_decimal(amount),
        canonical_decimal(fee),
        normalized_text(name),
        normalized_text(store),
        normalized_text(note),
    ]
    .join("\u{1f}")
}

fn dateless_economic_fingerprint(account: &str, unit: &str, amount: &str, fee: &str) -> String {
    [
        normalized_text(account),
        normalized_text(unit),
        canonical_decimal(amount),
        canonical_decimal(fee),
    ]
    .join("\u{1f}")
}

fn normalized_text(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn canonical_decimal(value: &str) -> String {
    value
        .trim()
        .replace(',', "")
        .parse::<f64>()
        .map(|value| format!("{:.8}", value.abs()))
        .unwrap_or_else(|_| value.trim().to_string())
}

fn unique_ids<'a>(
    entity_type: &'static str,
    ids: impl Iterator<Item = &'a String>,
    errors: &mut Vec<Issue>,
) -> HashSet<String> {
    let mut seen = HashSet::new();
    for id in ids {
        if id.is_empty() {
            errors.push(issue(
                "missing_source_id",
                entity_type,
                "",
                "sourceId",
                "Every neutral entity requires a stable source ID.",
            ));
        } else if !seen.insert(id.clone()) {
            errors.push(issue(
                "duplicate_source_id",
                entity_type,
                id,
                "sourceId",
                "Source IDs must be unique within an entity type.",
            ));
        }
    }
    seen
}

fn require_reference(
    entity_type: &'static str,
    source_id: &str,
    field: &str,
    target_id: &str,
    available: &HashSet<String>,
    errors: &mut Vec<Issue>,
) {
    if target_id.is_empty() {
        errors.push(issue(
            "missing_required_reference",
            entity_type,
            source_id,
            field,
            "The required source reference is empty.",
        ));
    } else if !available.contains(target_id) {
        errors.push(issue(
            "missing_reference_target",
            entity_type,
            source_id,
            field,
            format!("Referenced source ID {target_id} is not included."),
        ));
    }
}

fn optional_reference(
    entity_type: &'static str,
    source_id: &str,
    field: &str,
    target_id: &str,
    available: &HashSet<String>,
    errors: &mut Vec<Issue>,
) {
    if !target_id.is_empty() {
        require_reference(entity_type, source_id, field, target_id, available, errors);
    }
}

fn validate_decimal(
    entity_type: &'static str,
    source_id: &str,
    field: &str,
    value: &str,
    errors: &mut Vec<Issue>,
) {
    parse_decimal(entity_type, source_id, field, value, errors);
}

fn parse_decimal(
    entity_type: &'static str,
    source_id: &str,
    field: &str,
    value: &str,
    errors: &mut Vec<Issue>,
) -> Option<Decimal> {
    match value.trim().parse::<Decimal>() {
        Ok(number) => Some(number),
        Err(_) => {
            errors.push(issue(
                "invalid_decimal",
                entity_type,
                source_id,
                field,
                "Expected an exact decimal string preserved from the Realm value.",
            ));
            None
        }
    }
}

fn enum_counts(values: impl Iterator<Item = i64>) -> BTreeMap<i64, usize> {
    let mut counts = BTreeMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    counts
}

fn issue(
    code: &'static str,
    entity_type: &'static str,
    source_id: impl Into<String>,
    field: impl Into<String>,
    detail: impl Into<String>,
) -> Issue {
    Issue {
        code,
        entity_type,
        source_id: source_id.into(),
        field: field.into(),
        detail: detail.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_relationship_complete_synthetic_bundle() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let bundle: NeutralBundle = serde_json::from_slice(fixture).unwrap();
        let review = validate(&bundle, None);
        assert_eq!(review.error_count, 0);
        assert!(review.ready_for_mapping);
        assert!(!review.ready_for_import);
        assert_eq!(review.entity_counts["transfers"], 1);
        assert_eq!(review.entity_counts["allocationGroups"], 1);
        assert_eq!(review.entity_counts["units"], 2);
        assert_eq!(review.entity_counts["currencyConversions"], 1);
    }

    #[test]
    fn reports_invalid_allocation_sums_actionably() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let mut value: serde_json::Value = serde_json::from_slice(fixture).unwrap();
        value["allocationGroups"][0]["allocations"][1]["amount"] = "7.99".into();
        let bundle: NeutralBundle = serde_json::from_value(value).unwrap();
        let review = validate(&bundle, None);
        let issue = review
            .errors
            .iter()
            .find(|issue| issue.code == "allocation_sum_mismatch")
            .expect("allocation sum error");
        assert_eq!(issue.entity_type, "allocationGroup");
        assert_eq!(issue.source_id, "allocation-group-expense");
        assert!(issue.detail.contains("19.99"));
        assert!(issue.detail.contains("20.00"));
        assert!(!review.ready_for_mapping);
    }

    #[test]
    fn reports_negative_and_unknown_category_allocations() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let mut value: serde_json::Value = serde_json::from_slice(fixture).unwrap();
        value["allocationGroups"][0]["allocations"][0]["amount"] = "-1".into();
        value["allocationGroups"][0]["allocations"][0]["categoryId"] = "missing-category".into();
        let bundle: NeutralBundle = serde_json::from_value(value).unwrap();
        let review = validate(&bundle, None);
        assert!(review.errors.iter().any(|issue| {
            issue.code == "negative_allocation_amount" && issue.entity_type == "categoryAllocation"
        }));
        assert!(review.errors.iter().any(|issue| {
            issue.code == "missing_reference_target"
                && issue.entity_type == "categoryAllocation"
                && issue.field == "categoryId"
        }));
    }

    #[test]
    fn reports_missing_relationship_targets_actionably() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let mut value: serde_json::Value = serde_json::from_slice(fixture).unwrap();
        value["transfers"][0]["inRecordId"] = "missing-record".into();
        let bundle: NeutralBundle = serde_json::from_value(value).unwrap();
        let review = validate(&bundle, None);
        assert!(review.errors.iter().any(|issue| {
            issue.code == "missing_reference_target" && issue.entity_type == "transfer"
        }));
    }

    #[test]
    fn ambiguous_relationships_remain_unresolved_in_follow_up_plan() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let mut value: serde_json::Value = serde_json::from_slice(fixture).unwrap();
        value["relationshipEdges"][0]["targetKindEvidence"] = "unknown".into();
        value["relationshipEdges"][0]["targetIncluded"] = false.into();
        let bundle: NeutralBundle = serde_json::from_value(value).unwrap();
        let mapping = MappingConfig {
            version: 1,
            source_namespace: "TEST_REALM".to_string(),
            raw_types: BTreeMap::new(),
            category_mappings: BTreeMap::new(),
        };
        let plan = build_follow_up_plan(&bundle, &mapping).unwrap();
        assert!(plan.record_link_candidates.is_empty());
        let unresolved = plan
            .unresolved_assignments
            .iter()
            .find(|item| item.source_kind == "recordRelationship")
            .expect("ambiguous relationship review item");
        assert_eq!(unresolved.source_id, "record-refund");
        assert_eq!(unresolved.related_id, "record-expense");
        assert!(unresolved.reason.contains("unknown"));
    }

    #[test]
    fn accepts_reviewed_category_mapping_supersets_for_representative_subsets() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let bundle: NeutralBundle = serde_json::from_slice(fixture).unwrap();
        let mapping = MappingConfig {
            version: 1,
            source_namespace: "TEST_REALM".to_string(),
            raw_types: BTreeMap::new(),
            category_mappings: BTreeMap::from([(
                "classification-outside-subset".to_string(),
                "existing-category".to_string(),
            )]),
        };

        let plan = build_follow_up_plan(&bundle, &mapping).unwrap();

        assert!(plan.category_assignments.is_empty());
    }

    #[test]
    fn reports_missing_units_actionably() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let mut value: serde_json::Value = serde_json::from_slice(fixture).unwrap();
        value["records"][0]["unitId"] = "MISSING".into();
        let bundle: NeutralBundle = serde_json::from_value(value).unwrap();
        let review = validate(&bundle, None);
        assert!(review.errors.iter().any(|issue| {
            issue.code == "missing_reference_target"
                && issue.entity_type == "record"
                && issue.field == "unitId"
        }));
    }

    #[test]
    fn rejects_invalid_unit_conversion_shapes() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let mut value: serde_json::Value = serde_json::from_slice(fixture).unwrap();
        value["currencyConversions"][0]["exchangeRate"] = "0".into();
        value["currencyConversions"][0]["targetUnitId"] = "POINT".into();
        let bundle: NeutralBundle = serde_json::from_value(value).unwrap();
        let review = validate(&bundle, None);
        assert!(review.errors.iter().any(|issue| {
            issue.code == "non_positive_conversion_rate"
                && issue.entity_type == "currencyConversion"
        }));
        assert!(review.errors.iter().any(|issue| {
            issue.code == "self_referential_conversion" && issue.entity_type == "currencyConversion"
        }));
        assert!(!review.ready_for_mapping);
    }

    #[test]
    fn emits_only_aggregate_enum_crosswalk_evidence() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let bundle: NeutralBundle = serde_json::from_slice(fixture).unwrap();
        let csv = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/representative-realm-evidence.csv");
        let evidence = build_enum_evidence(&bundle, &csv).unwrap();
        assert_eq!(evidence.uniquely_matched_count, 4);
        assert_eq!(evidence.crosswalk_counts[&0]["Expense"], 1);
        assert_eq!(evidence.crosswalk_counts[&2]["Transfer In"], 1);
        assert_eq!(evidence.crosswalk_counts[&2]["Transfer Out"], 1);
        assert_eq!(evidence.crosswalk_counts[&9]["Refund"], 1);
        assert_eq!(evidence.undated_csv_matched_count, 0);
        assert_eq!(evidence.undated_csv_economic_matched_count, 1);
        assert_eq!(
            evidence.undated_csv_economic_crosswalk_counts[&7]["Original Balance"],
            1
        );
        assert!(!evidence.unmatched_neutral_type_counts.contains_key(&7));
    }

    #[test]
    fn maps_synthetic_bundle_to_existing_import_csv() {
        let fixture = include_bytes!("../fixtures/representative-realm-neutral-v1.json");
        let bundle: NeutralBundle = serde_json::from_slice(fixture).unwrap();
        let mapping = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/representative-realm-mapping-v1.json");
        let output = std::env::temp_dir().join(format!(
            "wealthfolio-neutral-mapping-test-{}",
            std::process::id()
        ));
        if output.exists() {
            fs::remove_dir_all(&output).unwrap();
        }
        fs::create_dir_all(&output).unwrap();

        write_import_mapping(&bundle, &mapping, &output).unwrap();

        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("mapping-manifest.json")).unwrap())
                .unwrap();
        assert_eq!(manifest["emittedRowCount"], 5);
        assert_eq!(manifest["openingBalanceRowCount"], 1);
        assert_eq!(manifest["skippedEventDefinitionCount"], 1);
        assert_eq!(manifest["skippedUnmappedTypeCounts"]["7"], 1);
        assert_eq!(manifest["sourceNamespace"], "TEST_REALM");
        assert_eq!(manifest["relationshipFollowUpCounts"]["projects"], 1);
        assert_eq!(manifest["relationshipFollowUpCounts"]["tags"], 2);
        let follow_up: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("follow-up-plan.json")).unwrap()).unwrap();
        assert_eq!(
            follow_up["categoryAssignments"].as_array().unwrap().len(),
            2
        );
        assert_eq!(
            follow_up["categoryAssignments"][0]["categoryId"],
            "cat_food_restaurants"
        );
        assert_eq!(
            follow_up["applicationContract"]["assignCategory"],
            "POST /api/v1/spending/assignments/bulk after resolving each Activity by sourceSystem + sourceRecordId; use taxonomyId=spending_categories"
        );
        let mut native_effects = BTreeMap::new();
        for account in manifest["accounts"].as_array().unwrap() {
            let source_account_id = account["sourceAccountId"].as_str().unwrap();
            let file = account["file"].as_str().unwrap();
            let mut reader = csv::Reader::from_path(output.join(file)).unwrap();
            let effect = reader
                .deserialize::<ImportCsvRow>()
                .map(|row| {
                    let row = row.unwrap();
                    let amount = row.amount.parse::<Decimal>().unwrap();
                    match row.activity_type.as_str() {
                        "DEPOSIT" | "CREDIT" | "TRANSFER_IN" => amount,
                        "WITHDRAWAL" | "FEE" | "TAX" | "TRANSFER_OUT" => -amount,
                        value => panic!("unhandled mapped Activity type {value}"),
                    }
                })
                .sum::<Decimal>();
            native_effects.insert(source_account_id.to_string(), effect);
        }
        assert_eq!(native_effects["account-cash"], Decimal::new(50, 0));
        assert_eq!(native_effects["account-card"], Decimal::new(35, 0));
        let follow_up: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("follow-up-plan.json")).unwrap()).unwrap();
        assert_eq!(follow_up["sourceSystem"], "CSV:TEST_REALM");
        assert_eq!(follow_up["unitCandidates"].as_array().unwrap().len(), 2);
        assert_eq!(follow_up["unitCandidates"][1]["sourceRecordId"], "POINT");
        assert_eq!(follow_up["unitCandidates"][1]["rawDecimalPlace"], 4);
        assert_eq!(
            follow_up["unitCandidates"][1]["proposedKind"],
            serde_json::Value::Null
        );
        assert_eq!(follow_up["unitCandidates"][1]["needsReview"], true);
        assert_eq!(
            follow_up["valuationCandidates"].as_array().unwrap().len(),
            1
        );
        assert_eq!(follow_up["valuationCandidates"][0]["fromUnitCode"], "CAD");
        assert_eq!(follow_up["valuationCandidates"][0]["toUnitCode"], "POINT");
        assert_eq!(follow_up["valuationCandidates"][0]["rate"], "0.01234567");
        assert_eq!(
            follow_up["valuationCandidates"][0]["effectiveAt"],
            serde_json::Value::Null
        );
        assert_eq!(
            follow_up["applicationContract"]["updateSpendingSettings"],
            "PUT /api/v1/spending/settings with enabled=true and the complete reviewed CASH/CREDIT_CARD account ID set"
        );
        assert_eq!(
            follow_up["applicationContract"]["createUnit"],
            "POST /api/v1/spending/units with the existing NewUnit contract after matching built-in units and resolving every review reason"
        );
        assert_eq!(
            follow_up["recordLinkCandidates"][0]["sourceRecordId"],
            "record-refund"
        );
        assert_eq!(
            follow_up["recordLinkCandidates"][0]["targetSourceRecordId"],
            "record-expense"
        );
        assert_eq!(
            follow_up["recordLinkCandidates"][0]["proposedRelationshipType"],
            "refund_of"
        );
        assert_eq!(follow_up["recordLinkCandidates"][0]["needsReview"], true);
        assert_eq!(follow_up["labels"].as_array().unwrap().len(), 2);
        assert_eq!(
            follow_up["scheduleCandidates"][0]["sourceRecordId"],
            "record-recurring-definition"
        );
        assert_eq!(follow_up["scheduleCandidates"][0]["needsReview"], true);
        assert_eq!(
            follow_up["unresolvedAssignments"].as_array().unwrap().len(),
            1
        );
        let pre_import: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("pre-import-review.json")).unwrap())
                .unwrap();
        assert_eq!(pre_import["emittedTransactionRowCount"], 5);
        assert_eq!(pre_import["plannedAccountCount"], 2);
        assert_eq!(pre_import["plannedUnitCount"], 2);
        assert_eq!(pre_import["plannedValuationCount"], 1);
        assert_eq!(pre_import["plannedRecordLinkCount"], 1);
        assert_eq!(pre_import["plannedLabelCount"], 2);
        assert_eq!(pre_import["plannedLabelAssignmentCount"], 3);
        assert_eq!(pre_import["plannedCategoryAssignmentCount"], 2);
        assert_eq!(pre_import["recurringScheduleCandidateCount"], 1);
        assert_eq!(pre_import["unresolvedRelationshipCount"], 1);
        assert_eq!(pre_import["entitySummary"]["imported"], 0);
        assert_eq!(pre_import["entitySummary"]["matched"], 0);
        assert_eq!(pre_import["entitySummary"]["planned"], 17);
        assert_eq!(pre_import["entitySummary"]["skipped"], 2);
        assert_eq!(pre_import["entitySummary"]["unsupported"], 1);
        assert_eq!(pre_import["entitySummary"]["ambiguous"], 1);
        assert_eq!(pre_import["entitySummary"]["failed"], 0);
        assert_eq!(
            pre_import["entitySummary"]["matchedPendingExistingPreview"],
            true
        );
        assert_eq!(pre_import["readyForRelationshipCommit"], false);
        let reconciliation_template_path = output.join("reconciliation-input-template.json");
        let mut reconciliation: serde_json::Value =
            serde_json::from_slice(&fs::read(&reconciliation_template_path).unwrap()).unwrap();
        assert_eq!(
            reconciliation["accountImports"].as_array().unwrap().len(),
            2
        );
        assert_eq!(reconciliation["entityOutcomes"]["accounts"]["expected"], 2);
        assert_eq!(
            reconciliation["entityOutcomes"]["ambiguousRelationships"]["expected"],
            1
        );
        let incomplete_output = std::env::temp_dir().join(format!(
            "wealthfolio-neutral-incomplete-reconciliation-test-{}",
            std::process::id()
        ));
        if incomplete_output.exists() {
            fs::remove_dir_all(&incomplete_output).unwrap();
        }
        reconcile_to_directory(&reconciliation_template_path, &incomplete_output).unwrap();
        let incomplete_report: serde_json::Value = serde_json::from_slice(
            &fs::read(incomplete_output.join("reconciliation-report.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(incomplete_report["complete"], false);
        assert_eq!(incomplete_report["readyForFinalCommit"], false);
        assert!(!incomplete_report["validationErrors"]
            .as_array()
            .unwrap()
            .is_empty());
        fs::remove_dir_all(incomplete_output).unwrap();
        let first_csv = fs::read_to_string(output.join("account-001.csv")).unwrap();
        let second_csv = fs::read_to_string(output.join("account-002.csv")).unwrap();
        assert!(first_csv.starts_with("Date,ActivityType,Amount,Currency"));
        assert!(second_csv.starts_with("Date,ActivityType,Amount,Currency"));
        let csv = first_csv + &second_csv;
        assert!(csv.contains("OPENING_BALANCE"));
        assert!(csv.contains("opening-balance:account-cash"));
        assert!(csv.contains("Opening balance imported from source account"));
        assert!(csv.contains("TEST_REALM,record-expense,"));
        assert_eq!(csv.matches("transfer-1").count(), 2);
        assert!(csv.contains("TRANSFER_IN"));
        assert!(csv.contains("TRANSFER_OUT"));

        for account in reconciliation["accountImports"].as_array_mut().unwrap() {
            let expected = account["expectedRowCount"].as_u64().unwrap();
            account["importRunId"] = format!("import-run-{}", account["sourceAccountId"]).into();
            account["result"] = serde_json::json!({
                "total": expected,
                "imported": expected,
                "skipped": 0,
                "duplicates": 0,
                "success": true,
                "errorMessage": null
            });
        }
        for (name, item) in reconciliation["entityOutcomes"].as_object_mut().unwrap() {
            let expected = item["expected"].as_u64().unwrap();
            item["outcome"] = if name == "accounts" {
                serde_json::json!({
                    "imported": 0,
                    "matched": expected,
                    "skipped": 0,
                    "failed": 0
                })
            } else if name == "ambiguousRelationships" {
                serde_json::json!({
                    "imported": 0,
                    "matched": 0,
                    "skipped": expected,
                    "failed": 0
                })
            } else {
                serde_json::json!({
                    "imported": expected,
                    "matched": 0,
                    "skipped": 0,
                    "failed": 0
                })
            };
        }
        let filled_reconciliation = output.join("filled-reconciliation.json");
        fs::write(
            &filled_reconciliation,
            serde_json::to_vec_pretty(&reconciliation).unwrap(),
        )
        .unwrap();
        let reconciliation_output = std::env::temp_dir().join(format!(
            "wealthfolio-neutral-reconciliation-test-{}",
            std::process::id()
        ));
        if reconciliation_output.exists() {
            fs::remove_dir_all(&reconciliation_output).unwrap();
        }
        reconcile_to_directory(&filled_reconciliation, &reconciliation_output).unwrap();
        let report: serde_json::Value = serde_json::from_slice(
            &fs::read(reconciliation_output.join("reconciliation-report.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(report["complete"], true);
        assert_eq!(report["readyForFinalCommit"], true);
        assert_eq!(report["summary"]["imported"], 17);
        assert_eq!(report["summary"]["matched"], 2);
        assert_eq!(report["summary"]["skipped"], 3);
        assert_eq!(report["summary"]["unsupported"], 1);
        assert_eq!(report["summary"]["ambiguous"], 1);
        assert_eq!(report["summary"]["failed"], 0);
        assert!(report["validationErrors"].as_array().unwrap().is_empty());
        fs::remove_dir_all(reconciliation_output).unwrap();

        let mut failed_reconciliation = reconciliation.clone();
        let failed_account = &mut failed_reconciliation["accountImports"][0];
        let failed_expected = failed_account["expectedRowCount"].as_u64().unwrap();
        failed_account["result"] = serde_json::json!({
            "total": failed_expected,
            "imported": 0,
            "skipped": 0,
            "duplicates": 0,
            "success": false,
            "errorMessage": "synthetic transaction failure"
        });
        let failed_input = output.join("failed-reconciliation.json");
        fs::write(
            &failed_input,
            serde_json::to_vec_pretty(&failed_reconciliation).unwrap(),
        )
        .unwrap();
        let failed_output = std::env::temp_dir().join(format!(
            "wealthfolio-neutral-failed-reconciliation-test-{}",
            std::process::id()
        ));
        if failed_output.exists() {
            fs::remove_dir_all(&failed_output).unwrap();
        }
        reconcile_to_directory(&failed_input, &failed_output).unwrap();
        let failed_report: serde_json::Value = serde_json::from_slice(
            &fs::read(failed_output.join("reconciliation-report.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(failed_report["complete"], true);
        assert_eq!(failed_report["readyForFinalCommit"], false);
        assert_eq!(failed_report["summary"]["failed"], failed_expected);
        assert!(failed_report["validationErrors"]
            .as_array()
            .unwrap()
            .is_empty());
        fs::remove_dir_all(failed_output).unwrap();

        let mut undercounted_reconciliation = reconciliation.clone();
        let undercounted_account = &mut undercounted_reconciliation["accountImports"][0];
        let undercounted_total = undercounted_account["expectedRowCount"].as_u64().unwrap();
        undercounted_account["result"]["imported"] = (undercounted_total - 1).into();
        let undercounted_input = output.join("undercounted-reconciliation.json");
        fs::write(
            &undercounted_input,
            serde_json::to_vec_pretty(&undercounted_reconciliation).unwrap(),
        )
        .unwrap();
        let undercounted_output = std::env::temp_dir().join(format!(
            "wealthfolio-neutral-undercounted-reconciliation-test-{}",
            std::process::id()
        ));
        if undercounted_output.exists() {
            fs::remove_dir_all(&undercounted_output).unwrap();
        }
        reconcile_to_directory(&undercounted_input, &undercounted_output).unwrap();
        let undercounted_report: serde_json::Value = serde_json::from_slice(
            &fs::read(undercounted_output.join("reconciliation-report.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(undercounted_report["complete"], false);
        assert_eq!(undercounted_report["readyForFinalCommit"], false);
        assert!(undercounted_report["validationErrors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|error| error.as_str().unwrap().contains("every row")));
        fs::remove_dir_all(undercounted_output).unwrap();

        let retry_output = std::env::temp_dir().join(format!(
            "wealthfolio-neutral-mapping-retry-test-{}",
            std::process::id()
        ));
        if retry_output.exists() {
            fs::remove_dir_all(&retry_output).unwrap();
        }
        fs::create_dir_all(&retry_output).unwrap();
        write_import_mapping(&bundle, &mapping, &retry_output).unwrap();
        for file in [
            "mapping-manifest.json",
            "follow-up-plan.json",
            "pre-import-review.json",
            "reconciliation-input-template.json",
            "account-001.csv",
            "account-002.csv",
        ] {
            assert_eq!(
                fs::read(output.join(file)).unwrap(),
                fs::read(retry_output.join(file)).unwrap(),
                "repeated mapping must produce byte-identical {file}"
            );
        }
        fs::remove_dir_all(retry_output).unwrap();
        fs::remove_dir_all(output).unwrap();
    }
}
