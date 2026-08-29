use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NeutralBundle {
    records: Vec<SourceRecord>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SourceRecord {
    source_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    store: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    is_event: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MappingConfig {
    source_namespace: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchResponse {
    items: Vec<SearchItem>,
    total_count: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchItem {
    source_system: Option<String>,
    source_record_id: Option<String>,
    spending_record: Option<ImportedRecord>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportedRecord {
    id: String,
    title: Option<String>,
    memo: Option<String>,
    merchant_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Merchant {
    id: String,
    canonical_name: String,
}

#[derive(Debug, Default)]
struct ProposedRecord {
    imported: Option<ImportedRecord>,
    titles: BTreeSet<String>,
    memos: BTreeSet<String>,
    merchants: BTreeSet<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplicationReport {
    version: u32,
    mode: &'static str,
    source_system: String,
    source_record_count: usize,
    resolved_source_record_count: usize,
    resolved_spending_record_count: usize,
    proposed_title_count: usize,
    proposed_memo_count: usize,
    proposed_merchant_assignment_count: usize,
    created_merchant_count: usize,
    updated_spending_record_count: usize,
    skipped_existing_field_count: usize,
    unresolved_source_record_count: usize,
    ambiguous_field_count: usize,
    failed_count: usize,
}

pub fn apply(
    neutral_path: &Path,
    mapping_path: &Path,
    output: &Path,
    base_url: &str,
    commit: bool,
) -> Result<()> {
    ensure_empty_output(output)?;
    let bundle: NeutralBundle = serde_json::from_slice(
        &fs::read(neutral_path)
            .with_context(|| format!("failed to read {}", neutral_path.display()))?,
    )?;
    let mapping: MappingConfig = serde_json::from_slice(
        &fs::read(mapping_path)
            .with_context(|| format!("failed to read {}", mapping_path.display()))?,
    )?;
    let source_system = format!(
        "CSV:{}",
        mapping.source_namespace.trim().to_ascii_uppercase()
    );
    let client = Client::builder().build()?;
    let items = fetch_imported_items(&client, base_url)?;

    let imported_by_source = items
        .into_iter()
        .filter(|item| item.source_system.as_deref() == Some(source_system.as_str()))
        .filter_map(|item| Some((item.source_record_id?, item.spending_record?)))
        .collect::<BTreeMap<_, _>>();

    let source_record_count = bundle
        .records
        .iter()
        .filter(|record| !record.is_event)
        .count();
    let mut resolved_source_record_count = 0;
    let mut proposals = BTreeMap::<String, ProposedRecord>::new();
    for source in bundle.records.iter().filter(|record| !record.is_event) {
        let Some(imported) = imported_by_source.get(&source.source_id) else {
            continue;
        };
        resolved_source_record_count += 1;
        let proposal = proposals.entry(imported.id.clone()).or_default();
        proposal.imported.get_or_insert_with(|| imported.clone());
        insert_nonempty(&mut proposal.titles, &source.name);
        insert_nonempty(&mut proposal.memos, &source.description);
        insert_nonempty(&mut proposal.merchants, &source.store);
    }

    let mut merchants = fetch_merchants(&client, base_url)?
        .into_iter()
        .map(|merchant| (normalize(&merchant.canonical_name), merchant))
        .collect::<BTreeMap<_, _>>();
    let mut report = ApplicationReport {
        version: 1,
        mode: if commit { "commit" } else { "dry_run" },
        source_system,
        source_record_count,
        resolved_source_record_count,
        resolved_spending_record_count: proposals.len(),
        proposed_title_count: 0,
        proposed_memo_count: 0,
        proposed_merchant_assignment_count: 0,
        created_merchant_count: 0,
        updated_spending_record_count: 0,
        skipped_existing_field_count: 0,
        unresolved_source_record_count: source_record_count - resolved_source_record_count,
        ambiguous_field_count: 0,
        failed_count: 0,
    };

    for (record_id, proposal) in proposals {
        let imported = proposal
            .imported
            .expect("resolved proposal has imported record");
        let title = one_value(&proposal.titles, &mut report.ambiguous_field_count);
        let memo = one_value(&proposal.memos, &mut report.ambiguous_field_count);
        let merchant_name = one_value(&proposal.merchants, &mut report.ambiguous_field_count);
        let title_to_apply = missing_value(imported.title.as_deref(), title, &mut report);
        let memo_to_apply = missing_value(imported.memo.as_deref(), memo, &mut report);
        let merchant_to_apply = if imported.merchant_id.is_some() {
            if merchant_name.is_some() {
                report.skipped_existing_field_count += 1;
            }
            None
        } else {
            merchant_name
        };

        report.proposed_title_count += usize::from(title_to_apply.is_some());
        report.proposed_memo_count += usize::from(memo_to_apply.is_some());
        report.proposed_merchant_assignment_count += usize::from(merchant_to_apply.is_some());
        if !commit {
            continue;
        }

        let result = (|| -> Result<bool> {
            let mut changed = false;
            if title_to_apply.is_some() || memo_to_apply.is_some() {
                let mut body = serde_json::Map::new();
                if let Some(title) = title_to_apply {
                    body.insert("title".to_string(), title.into());
                }
                if let Some(memo) = memo_to_apply {
                    body.insert("memo".to_string(), memo.into());
                }
                client
                    .put(format!(
                        "{}/spending/records/{}",
                        trim_base(base_url),
                        record_id
                    ))
                    .json(&serde_json::Value::Object(body))
                    .send()?
                    .error_for_status()?;
                changed = true;
            }
            if let Some(name) = merchant_to_apply {
                let key = normalize(name);
                let merchant_id = if let Some(merchant) = merchants.get(&key) {
                    merchant.id.clone()
                } else {
                    let merchant = client
                        .post(format!("{}/spending/merchants", trim_base(base_url)))
                        .json(&serde_json::json!({
                            "canonicalName": name,
                            "defaultCategoryId": null,
                        }))
                        .send()?
                        .error_for_status()?
                        .json::<Merchant>()?;
                    report.created_merchant_count += 1;
                    let id = merchant.id.clone();
                    merchants.insert(key, merchant);
                    id
                };
                client
                    .put(format!(
                        "{}/spending/records/{}/merchant",
                        trim_base(base_url),
                        record_id
                    ))
                    .json(&serde_json::json!({ "merchantId": merchant_id }))
                    .send()?
                    .error_for_status()?;
                changed = true;
            }
            Ok(changed)
        })();
        match result {
            Ok(true) => report.updated_spending_record_count += 1,
            Ok(false) => {}
            Err(_) => report.failed_count += 1,
        }
    }

    fs::create_dir_all(output)?;
    fs::write(
        output.join("record-metadata-application.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    if report.failed_count > 0 {
        bail!("{} record metadata updates failed", report.failed_count);
    }
    Ok(())
}

fn fetch_imported_items(client: &Client, base_url: &str) -> Result<Vec<SearchItem>> {
    let mut items = Vec::new();
    loop {
        let response = client
            .post(format!(
                "{}/spending/cash-activities/search",
                trim_base(base_url)
            ))
            .json(&serde_json::json!({
                "offset": items.len(),
                "limit": 250,
                "sortBy": "date",
                "sortDir": "desc",
            }))
            .send()?
            .error_for_status()?
            .json::<SearchResponse>()?;
        items.extend(response.items);
        if items.len() >= response.total_count {
            return Ok(items);
        }
    }
}

fn fetch_merchants(client: &Client, base_url: &str) -> Result<Vec<Merchant>> {
    Ok(client
        .get(format!("{}/spending/merchants", trim_base(base_url)))
        .send()?
        .error_for_status()?
        .json()?)
}

fn ensure_empty_output(output: &Path) -> Result<()> {
    if output.exists() && output.read_dir()?.next().is_some() {
        bail!("output directory {} is not empty", output.display());
    }
    Ok(())
}

fn insert_nonempty(values: &mut BTreeSet<String>, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        values.insert(value.to_string());
    }
}

fn one_value<'a>(values: &'a BTreeSet<String>, ambiguous: &mut usize) -> Option<&'a str> {
    if values.len() > 1 {
        *ambiguous += 1;
        None
    } else {
        values.first().map(String::as_str)
    }
}

fn missing_value<'a>(
    existing: Option<&str>,
    proposed: Option<&'a str>,
    report: &mut ApplicationReport,
) -> Option<&'a str> {
    if existing.is_some_and(|value| !value.trim().is_empty()) {
        if proposed.is_some() {
            report.skipped_existing_field_count += 1;
        }
        None
    } else {
        proposed
    }
}

fn normalize(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn trim_base(value: &str) -> &str {
    value.trim_end_matches('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merchant_names_are_normalized_for_reuse() {
        assert_eq!(normalize("  Sample   SHOP  "), "sample shop");
    }

    #[test]
    fn ambiguous_values_are_not_selected() {
        let values = BTreeSet::from(["First".to_string(), "Second".to_string()]);
        let mut ambiguous = 0;
        assert_eq!(one_value(&values, &mut ambiguous), None);
        assert_eq!(ambiguous, 1);
    }

    #[test]
    fn existing_user_value_is_never_replaced() {
        let mut report = ApplicationReport {
            version: 1,
            mode: "dry_run",
            source_system: "CSV:TEST".to_string(),
            source_record_count: 1,
            resolved_source_record_count: 1,
            resolved_spending_record_count: 1,
            proposed_title_count: 0,
            proposed_memo_count: 0,
            proposed_merchant_assignment_count: 0,
            created_merchant_count: 0,
            updated_spending_record_count: 0,
            skipped_existing_field_count: 0,
            unresolved_source_record_count: 0,
            ambiguous_field_count: 0,
            failed_count: 0,
        };
        assert_eq!(
            missing_value(Some("User title"), Some("Imported title"), &mut report),
            None
        );
        assert_eq!(report.skipped_existing_field_count, 1);
    }
}
