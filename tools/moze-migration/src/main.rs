use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::path::PathBuf;

use anyhow::{anyhow, bail, Context, Result};
use chrono::{LocalResult, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

mod neutral;
mod record_metadata;

const DEFAULT_SAMPLE_LIMIT: usize = 48;
const DEFAULT_TIMEZONE_CUTOVER: &str = "2021-08-18";

#[derive(Debug)]
struct Options {
    input: InputSource,
    output: PathBuf,
    evidence_csv: Option<PathBuf>,
    mapping: Option<PathBuf>,
    timezone: Tz,
    historical_timezone: Tz,
    timezone_cutover: NaiveDate,
    limit: Option<usize>,
    opening_date: Option<NaiveDate>,
    apply_record_metadata: bool,
    base_url: String,
    commit: bool,
}

#[derive(Debug)]
enum InputSource {
    Csv(PathBuf),
    Neutral(PathBuf),
    Reconciliation(PathBuf),
}

#[derive(Debug, Deserialize)]
struct MozeCsvRow {
    #[serde(rename = "Account")]
    account: String,
    #[serde(rename = "Currency")]
    currency: String,
    #[serde(rename = "Type")]
    kind: String,
    #[serde(rename = "Main Category")]
    main_category: String,
    #[serde(rename = "Subcategory")]
    subcategory: String,
    #[serde(rename = "Price")]
    price: String,
    #[serde(rename = "Fee")]
    fee: String,
    #[serde(rename = "Discount")]
    discount: String,
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Store")]
    store: String,
    #[serde(rename = "Date")]
    date: String,
    #[serde(rename = "Time")]
    time: String,
    #[serde(rename = "Project")]
    project: String,
    #[serde(rename = "Note")]
    note: String,
    #[serde(rename = "Tags")]
    tags: String,
    #[serde(rename = "Target")]
    target: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
struct WealthfolioCsvRow {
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
struct AccountOutput {
    source_account: String,
    file: String,
    row_count: usize,
    units: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct WarningCounts {
    missing_date: usize,
    zero_opening_balance_skipped: usize,
    unsupported_type: usize,
    relationship_data_unavailable: usize,
    category_allocation_requires_follow_up: usize,
    label_assignment_requires_follow_up: usize,
    discount_requires_composite_follow_up: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    bundle_version: u32,
    mode: String,
    source_format: String,
    source_row_count: usize,
    source_account_count: usize,
    selected_row_count: usize,
    emitted_row_count: usize,
    timezone: String,
    historical_timezone: String,
    timezone_cutover: String,
    accounts: Vec<AccountOutput>,
    source_type_counts: BTreeMap<String, usize>,
    source_unit_counts: BTreeMap<String, usize>,
    selected_type_counts: BTreeMap<String, usize>,
    selected_unit_counts: BTreeMap<String, usize>,
    warning_counts: WarningCounts,
    unsupported_relationships: Vec<&'static str>,
    existing_import_instructions: Vec<&'static str>,
}

fn main() -> Result<()> {
    let options = parse_options()?;
    match &options.input {
        InputSource::Csv(_) => convert(options),
        InputSource::Neutral(path) if options.apply_record_metadata => {
            let mapping = options
                .mapping
                .as_deref()
                .ok_or_else(|| anyhow!("--apply-record-metadata requires --mapping"))?;
            record_metadata::apply(
                path,
                mapping,
                &options.output,
                &options.base_url,
                options.commit,
            )
        }
        InputSource::Neutral(path) => neutral::validate_to_directory(
            path,
            &options.output,
            options.evidence_csv.as_deref(),
            options.mapping.as_deref(),
        ),
        InputSource::Reconciliation(path) => neutral::reconcile_to_directory(path, &options.output),
    }
}

fn parse_options() -> Result<Options> {
    let mut args = env::args().skip(1);
    let mut input = None;
    let mut neutral_input = None;
    let mut reconciliation_input = None;
    let mut evidence_csv = None;
    let mut mapping = None;
    let mut output = None;
    let mut timezone = "America/Vancouver".parse::<Tz>().unwrap();
    let mut historical_timezone = "Asia/Taipei".parse::<Tz>().unwrap();
    let mut timezone_cutover =
        NaiveDate::parse_from_str(DEFAULT_TIMEZONE_CUTOVER, "%Y-%m-%d").unwrap();
    let mut limit = Some(DEFAULT_SAMPLE_LIMIT);
    let mut opening_date = None;
    let mut apply_record_metadata = false;
    let mut base_url = "http://127.0.0.1:8088/api/v1".to_string();
    let mut commit = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input" => input = args.next().map(PathBuf::from),
            "--neutral-input" => neutral_input = args.next().map(PathBuf::from),
            "--reconciliation-input" => reconciliation_input = args.next().map(PathBuf::from),
            "--evidence-csv" => evidence_csv = args.next().map(PathBuf::from),
            "--mapping" => mapping = args.next().map(PathBuf::from),
            "--output" => output = args.next().map(PathBuf::from),
            "--timezone" => {
                timezone = args
                    .next()
                    .ok_or_else(|| anyhow!("--timezone requires an IANA timezone"))?
                    .parse()
                    .map_err(|_| anyhow!("invalid IANA timezone"))?;
            }
            "--historical-timezone" => {
                historical_timezone = args
                    .next()
                    .ok_or_else(|| anyhow!("--historical-timezone requires an IANA timezone"))?
                    .parse()
                    .map_err(|_| anyhow!("invalid historical IANA timezone"))?;
            }
            "--timezone-cutover" => {
                timezone_cutover = NaiveDate::parse_from_str(
                    &args
                        .next()
                        .ok_or_else(|| anyhow!("--timezone-cutover requires YYYY-MM-DD"))?,
                    "%Y-%m-%d",
                )
                .context("invalid --timezone-cutover")?;
            }
            "--limit" => {
                let value = args
                    .next()
                    .ok_or_else(|| anyhow!("--limit requires a positive integer"))?;
                limit = Some(value.parse().context("invalid --limit")?);
            }
            "--all" => limit = None,
            "--opening-date" => {
                opening_date = Some(
                    NaiveDate::parse_from_str(
                        &args
                            .next()
                            .ok_or_else(|| anyhow!("--opening-date requires YYYY-MM-DD"))?,
                        "%Y-%m-%d",
                    )
                    .context("invalid --opening-date")?,
                );
            }
            "--apply-record-metadata" => apply_record_metadata = true,
            "--base-url" => {
                base_url = args
                    .next()
                    .ok_or_else(|| anyhow!("--base-url requires a URL"))?;
            }
            "--commit" => commit = true,
            "--help" | "-h" => {
                println!(
                    "moze-migration (--input EXPORT.csv | --neutral-input BUNDLE.json [--evidence-csv EXPORT.csv] [--mapping MAP.json] [--apply-record-metadata --base-url URL [--commit]] | --reconciliation-input RESULTS.json) --output DIR [--historical-timezone IANA] [--timezone-cutover YYYY-MM-DD] [--timezone IANA] [--limit N | --all] [--opening-date YYYY-MM-DD]\n\nCSV input defaults to a representative 48-row sample. Local timestamps before the cutover default to Asia/Taipei (UTC+8); timestamps on or after it default to America/Vancouver. Neutral input is validated and emits a review manifest. Optional CSV evidence emits only aggregate raw-type crosswalk counts. A mapping emits existing-import CSV only after structural validation. --apply-record-metadata resolves imported records through the Spending API and defaults to a dry run; --commit applies only missing title, memo, and merchant fields. Reconciliation validates a filled generated template and emits an aggregate-only report. The tool never opens a Wealthfolio database."
                );
                std::process::exit(0);
            }
            unknown => bail!("unknown argument {unknown}"),
        }
    }
    let input = match (input, neutral_input, reconciliation_input) {
        (Some(path), None, None) => InputSource::Csv(path),
        (None, Some(path), None) => InputSource::Neutral(path),
        (None, None, Some(path)) => InputSource::Reconciliation(path),
        (None, None, None) => {
            bail!("--input, --neutral-input, or --reconciliation-input is required")
        }
        _ => bail!("input modes are mutually exclusive"),
    };
    if evidence_csv.is_some() && !matches!(&input, InputSource::Neutral(_)) {
        bail!("--evidence-csv requires --neutral-input");
    }
    if mapping.is_some() && !matches!(&input, InputSource::Neutral(_)) {
        bail!("--mapping requires --neutral-input");
    }
    if apply_record_metadata && !matches!(&input, InputSource::Neutral(_)) {
        bail!("--apply-record-metadata requires --neutral-input");
    }
    if commit && !apply_record_metadata {
        bail!("--commit requires --apply-record-metadata");
    }
    Ok(Options {
        input,
        output: output.ok_or_else(|| anyhow!("--output is required"))?,
        evidence_csv,
        mapping,
        timezone,
        historical_timezone,
        timezone_cutover,
        limit,
        opening_date,
        apply_record_metadata,
        base_url,
        commit,
    })
}

fn convert(options: Options) -> Result<()> {
    if options.output.exists()
        && options
            .output
            .read_dir()
            .with_context(|| format!("failed to inspect {}", options.output.display()))?
            .next()
            .is_some()
    {
        bail!(
            "output directory {} is not empty; choose a new directory",
            options.output.display()
        );
    }
    let InputSource::Csv(input) = &options.input else {
        unreachable!("convert only accepts CSV input")
    };
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(input)
        .with_context(|| format!("failed to read {}", input.display()))?;
    let mut rows = Vec::new();
    for (index, result) in reader.deserialize::<MozeCsvRow>().enumerate() {
        rows.push((
            index + 2,
            result.with_context(|| format!("invalid CSV row {}", index + 2))?,
        ));
    }
    let source_row_count = rows.len();
    let source_account_count = rows
        .iter()
        .map(|(_, row)| row.account.as_str())
        .collect::<HashSet<_>>()
        .len();
    let source_type_counts = counts_by(&rows, |row| &row.kind);
    let source_unit_counts = counts_by(&rows, |row| &row.currency);
    let selected = representative_rows(rows, options.limit);
    fs::create_dir_all(&options.output)?;

    let mut type_counts = BTreeMap::new();
    let mut unit_counts = BTreeMap::new();
    let mut warnings = WarningCounts::default();
    let mut by_account: BTreeMap<String, Vec<(usize, WealthfolioCsvRow)>> = BTreeMap::new();
    for (line, row) in selected {
        *type_counts.entry(row.kind.clone()).or_default() += 1;
        *unit_counts.entry(row.currency.clone()).or_default() += 1;
        let Some(mapped) = map_row(
            line,
            &row,
            LocalTimezonePolicy {
                historical: options.historical_timezone,
                cutover: options.timezone_cutover,
                current: options.timezone,
            },
            options.opening_date,
            &mut warnings,
        )?
        else {
            continue;
        };
        by_account
            .entry(row.account.clone())
            .or_default()
            .push((line, mapped));
    }

    let mut accounts = Vec::new();
    let mut emitted_row_count = 0;
    for (index, (source_account, rows)) in by_account.into_iter().enumerate() {
        let filename = format!("account-{:03}.csv", index + 1);
        let path = options.output.join(&filename);
        let mut writer = csv::Writer::from_path(&path)?;
        let mut units = HashSet::new();
        for (_, row) in &rows {
            units.insert(row.currency.clone());
            writer.serialize(row)?;
        }
        writer.flush()?;
        let mut units: Vec<String> = units.into_iter().collect();
        units.sort();
        emitted_row_count += rows.len();
        accounts.push(AccountOutput {
            source_account,
            file: filename,
            row_count: rows.len(),
            units,
        });
    }

    warnings.relationship_data_unavailable = emitted_row_count;
    let manifest = Manifest {
        bundle_version: 1,
        mode: if options.limit.is_some() {
            "representative".to_string()
        } else {
            "full".to_string()
        },
        source_format: "moze_csv".to_string(),
        source_row_count,
        source_account_count,
        selected_row_count: type_counts.values().sum(),
        emitted_row_count,
        timezone: options.timezone.name().to_string(),
        historical_timezone: options.historical_timezone.name().to_string(),
        timezone_cutover: options.timezone_cutover.to_string(),
        accounts,
        source_type_counts,
        source_unit_counts,
        selected_type_counts: type_counts,
        selected_unit_counts: unit_counts,
        warning_counts: warnings,
        unsupported_relationships: vec![
            "transfer pairing",
            "refund/reward/repayment links",
            "composite record membership",
            "recurring definition and occurrence identity",
            "category allocation weights",
            "stable Realm record IDs",
        ],
        existing_import_instructions: vec![
            "Create or match each account listed in this manifest.",
            "Register every custom unit and valuation before importing its CSV rows.",
            "Open the existing account Activity CSV import workflow and select the corresponding account-NNN.csv file.",
            "Confirm Date, ActivityType, Amount, Currency, Fee, Comment, Subtype, SourceSystem, SourceRecordId, and TransferGroupId mappings in preview.",
            "Do not force-import warnings until the reconciliation manifest is understood.",
        ],
    };
    fs::write(
        options.output.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(())
}

fn counts_by<'a>(
    rows: &'a [(usize, MozeCsvRow)],
    key: impl Fn(&'a MozeCsvRow) -> &'a String,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for (_, row) in rows {
        *counts.entry(key(row).clone()).or_default() += 1;
    }
    counts
}

fn representative_rows(
    rows: Vec<(usize, MozeCsvRow)>,
    limit: Option<usize>,
) -> Vec<(usize, MozeCsvRow)> {
    let Some(limit) = limit else { return rows };
    if rows.len() <= limit {
        return rows;
    }
    let mut selected = HashSet::new();
    let mut types = HashSet::new();
    let mut units = HashSet::new();
    let mut accounts = HashSet::new();
    // Keep one of every source type, including the intentionally undated
    // opening-balance policy case.
    for (index, (_, row)) in rows.iter().enumerate() {
        if types.insert(row.kind.clone()) && selected.len() < limit {
            selected.insert(index);
        }
    }
    // Prefer dated examples for every unit so custom units actually reach the
    // generated import preview instead of being represented only by skipped
    // opening balances.
    for (index, (_, row)) in rows.iter().enumerate() {
        if !row.date.trim().is_empty()
            && units.insert(row.currency.clone())
            && selected.len() < limit
        {
            selected.insert(index);
        }
    }
    // Add account diversity next, then fill with dated rows.
    for (index, (_, row)) in rows.iter().enumerate() {
        if !row.date.trim().is_empty()
            && accounts.insert(row.account.clone())
            && accounts.len() <= 8
            && selected.len() < limit
        {
            selected.insert(index);
        }
    }
    for (index, (_, row)) in rows.iter().enumerate() {
        if selected.len() >= limit {
            break;
        }
        if !row.date.trim().is_empty() {
            selected.insert(index);
        }
    }
    for index in 0..rows.len() {
        if selected.len() >= limit {
            break;
        }
        selected.insert(index);
    }
    rows.into_iter()
        .enumerate()
        .filter_map(|(index, row)| selected.contains(&index).then_some(row))
        .collect()
}

fn map_row(
    line: usize,
    row: &MozeCsvRow,
    timezone: LocalTimezonePolicy,
    opening_date: Option<NaiveDate>,
    warnings: &mut WarningCounts,
) -> Result<Option<WealthfolioCsvRow>> {
    let Some((activity_type, subtype)) = map_type(&row.kind, &row.price) else {
        warnings.unsupported_type += 1;
        return Ok(None);
    };
    if row.kind.trim() == "Original Balance"
        && normalized_decimal(&row.price)
            .parse::<rust_decimal::Decimal>()
            .is_ok_and(|amount| amount.is_zero())
    {
        warnings.zero_opening_balance_skipped += 1;
        return Ok(None);
    }
    let date = if row.date.trim().is_empty() {
        let Some(date) = opening_date else {
            warnings.missing_date += 1;
            return Ok(None);
        };
        local_to_utc(
            date.and_time(NaiveTime::from_hms_opt(12, 0, 0).expect("valid noon")),
            timezone.for_date(date),
        )?
    } else {
        let date = NaiveDate::parse_from_str(row.date.trim(), "%m/%d/%Y")
            .with_context(|| format!("unsupported date on CSV line {line}"))?;
        let time = if row.time.trim().is_empty() {
            NaiveTime::from_hms_opt(12, 0, 0).expect("valid noon")
        } else {
            NaiveTime::parse_from_str(row.time.trim(), "%H:%M")
                .or_else(|_| NaiveTime::parse_from_str(row.time.trim(), "%H:%M:%S"))
                .with_context(|| format!("unsupported time on CSV line {line}"))?
        };
        local_to_utc(date.and_time(time), timezone.for_date(date))?
    };

    if !row.main_category.trim().is_empty() || !row.subcategory.trim().is_empty() {
        warnings.category_allocation_requires_follow_up += 1;
    }
    if !row.project.trim().is_empty() || !row.tags.trim().is_empty() {
        warnings.label_assignment_requires_follow_up += 1;
    }
    if !row.discount.trim().is_empty() && normalized_decimal(&row.discount) != "0" {
        warnings.discount_requires_composite_follow_up += 1;
    }
    let source_record_id = format!("moze-csv-line-{line}");
    let mut comment_parts = [
        row.name.trim(),
        row.store.trim(),
        row.note.trim(),
        row.target.trim(),
    ]
    .into_iter()
    .filter(|value| !value.is_empty())
    .map(str::to_string)
    .collect::<Vec<_>>();
    if !row.discount.trim().is_empty() {
        comment_parts.push(format!("Discount: {}", row.discount.trim()));
    }
    if row.kind.trim() == "Original Balance" {
        comment_parts.push(
            "Opening balance imported as a deposit using the confirmed effective-date policy."
                .to_string(),
        );
    }
    comment_parts.push(format!("Source key: {source_record_id}"));
    Ok(Some(WealthfolioCsvRow {
        date,
        activity_type: activity_type.to_string(),
        amount: normalized_decimal(&row.price),
        currency: row.currency.trim().to_uppercase(),
        fee: if row.kind == "Fee" {
            String::new()
        } else {
            normalized_decimal(&row.fee)
        },
        comment: comment_parts.join(" | "),
        subtype: subtype.unwrap_or_default().to_string(),
        source_system: "MOZE".to_string(),
        source_record_id,
        transfer_group_id: String::new(),
    }))
}

#[derive(Clone, Copy)]
struct LocalTimezonePolicy {
    historical: Tz,
    cutover: NaiveDate,
    current: Tz,
}

impl LocalTimezonePolicy {
    fn for_date(self, date: NaiveDate) -> Tz {
        if date < self.cutover {
            self.historical
        } else {
            self.current
        }
    }
}

fn map_type<'a>(kind: &str, price: &str) -> Option<(&'a str, Option<&'a str>)> {
    match kind.trim() {
        "Expense" => Some(("WITHDRAWAL", None)),
        "Transfer In" => Some(("TRANSFER_IN", None)),
        "Transfer Out" => Some(("TRANSFER_OUT", None)),
        "Reward" => Some(("CREDIT", Some("BONUS"))),
        "Income" => Some(("DEPOSIT", None)),
        "Receivable" => Some(("WITHDRAWAL", Some("RECEIVABLE"))),
        "Payable" => Some(("DEPOSIT", Some("PAYABLE"))),
        "Original Balance" => Some(("DEPOSIT", Some("OPENING_BALANCE"))),
        "Refund" => Some(("CREDIT", Some("REFUND"))),
        "Balance Adjustment" if price.trim().starts_with('-') => Some(("WITHDRAWAL", None)),
        "Balance Adjustment" => Some(("DEPOSIT", None)),
        "Fee" => Some(("FEE", None)),
        "Discount" => Some(("CREDIT", Some("REBATE"))),
        _ => None,
    }
}

fn local_to_utc(value: NaiveDateTime, timezone: Tz) -> Result<String> {
    let localized = match timezone.from_local_datetime(&value) {
        LocalResult::Single(value) => value,
        LocalResult::Ambiguous(first, _) => first,
        LocalResult::None => bail!("local timestamp {value} does not exist in {timezone}"),
    };
    Ok(localized.with_timezone(&Utc).to_rfc3339())
}

fn normalized_decimal(value: &str) -> String {
    value.trim().trim_start_matches('-').replace(',', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_supported_moze_types_explicitly() {
        assert_eq!(map_type("Expense", "12"), Some(("WITHDRAWAL", None)));
        assert_eq!(map_type("Refund", "12"), Some(("CREDIT", Some("REFUND"))));
        assert_eq!(map_type("Reward", "12"), Some(("CREDIT", Some("BONUS"))));
        assert_eq!(map_type("unknown", "12"), None);
    }

    #[test]
    fn representative_selection_keeps_each_type_and_unit() {
        let rows = vec![
            (2, fixture("Expense", "CAD")),
            (3, fixture("Expense", "POINT")),
            (4, fixture("Refund", "CAD")),
            (5, fixture("Expense", "CAD")),
        ];
        let selected = representative_rows(rows, Some(3));
        assert_eq!(selected.len(), 3);
        assert!(selected.iter().any(|(_, row)| row.currency == "POINT"));
        assert!(selected.iter().any(|(_, row)| row.kind == "Refund"));
    }

    #[test]
    fn representative_fixture_emits_existing_import_csv_and_manifest() {
        let output = env::temp_dir().join(format!(
            "wealthfolio-moze-migration-test-{}",
            std::process::id()
        ));
        if output.exists() {
            fs::remove_dir_all(&output).unwrap();
        }
        convert(Options {
            input: InputSource::Csv(
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/representative-moze.csv"),
            ),
            output: output.clone(),
            evidence_csv: None,
            mapping: None,
            timezone: "America/Vancouver".parse().unwrap(),
            historical_timezone: "Asia/Taipei".parse().unwrap(),
            timezone_cutover: NaiveDate::from_ymd_opt(2021, 8, 18).unwrap(),
            limit: Some(48),
            opening_date: None,
            apply_record_metadata: false,
            base_url: "http://127.0.0.1:8088/api/v1".to_string(),
            commit: false,
        })
        .unwrap();

        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(manifest["sourceRowCount"], 12);
        assert_eq!(manifest["emittedRowCount"], 11);
        assert_eq!(manifest["warningCounts"]["missingDate"], 1);
        assert_eq!(manifest["historicalTimezone"], "Asia/Taipei");
        assert_eq!(manifest["timezoneCutover"], "2021-08-18");
        let first_csv = fs::read_to_string(output.join("account-001.csv")).unwrap();
        assert!(first_csv.starts_with("Date,ActivityType,Amount,Currency"));
        assert!(first_csv.contains("SourceSystem,SourceRecordId,TransferGroupId"));
        assert!(first_csv.contains("Source key: moze-csv-line-"));
        fs::remove_dir_all(output).unwrap();
    }

    #[test]
    fn applies_confirmed_historical_timezone_cutover() {
        let mut historical = fixture("Expense", "CAD");
        historical.date = "08/17/2021".to_string();
        historical.time = "12:00".to_string();
        let mut current = fixture("Expense", "CAD");
        current.date = "08/18/2021".to_string();
        current.time = "12:00".to_string();
        let mut warnings = WarningCounts::default();

        let historical = map_row(2, &historical, timezone_policy(), None, &mut warnings)
            .unwrap()
            .unwrap();
        let current = map_row(3, &current, timezone_policy(), None, &mut warnings)
            .unwrap()
            .unwrap();

        assert_eq!(historical.date, "2021-08-17T04:00:00+00:00");
        assert_eq!(current.date, "2021-08-18T19:00:00+00:00");
    }

    #[test]
    fn preserves_nonzero_opening_balance_and_skips_zero() {
        let mut opening = fixture("Original Balance", "CAD");
        opening.date.clear();
        opening.time.clear();
        opening.price = "1000.00".to_string();
        let mut warnings = WarningCounts::default();
        let mapped = map_row(
            2,
            &opening,
            timezone_policy(),
            Some(NaiveDate::from_ymd_opt(2021, 8, 17).unwrap()),
            &mut warnings,
        )
        .unwrap()
        .unwrap();
        assert_eq!(mapped.activity_type, "DEPOSIT");
        assert_eq!(mapped.subtype, "OPENING_BALANCE");
        assert_eq!(mapped.amount, "1000.00");
        assert_eq!(mapped.date, "2021-08-17T04:00:00+00:00");
        assert!(mapped
            .comment
            .contains("Opening balance imported as a deposit"));

        opening.price = "0".to_string();
        assert!(map_row(3, &opening, timezone_policy(), None, &mut warnings)
            .unwrap()
            .is_none());
        assert_eq!(warnings.zero_opening_balance_skipped, 1);
        assert_eq!(warnings.missing_date, 0);
    }

    fn timezone_policy() -> LocalTimezonePolicy {
        LocalTimezonePolicy {
            historical: "Asia/Taipei".parse().unwrap(),
            cutover: NaiveDate::from_ymd_opt(2021, 8, 18).unwrap(),
            current: "America/Vancouver".parse().unwrap(),
        }
    }

    fn fixture(kind: &str, currency: &str) -> MozeCsvRow {
        MozeCsvRow {
            account: "Sample".to_string(),
            currency: currency.to_string(),
            kind: kind.to_string(),
            main_category: String::new(),
            subcategory: String::new(),
            price: "1".to_string(),
            fee: String::new(),
            discount: String::new(),
            name: String::new(),
            store: String::new(),
            date: "01/02/2026".to_string(),
            time: "12:00".to_string(),
            project: String::new(),
            note: String::new(),
            tags: String::new(),
            target: String::new(),
        }
    }
}
