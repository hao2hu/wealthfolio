use std::collections::{HashMap, HashSet};

use rust_decimal::Decimal;
use serde::Deserialize;

const MANIFEST: &str = include_str!("fixtures/representative/manifest.json");
const TIER_A: &str = include_str!("fixtures/representative/tier-a-canonical.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fixture {
    id: String,
    accounts: Vec<Account>,
    units: Vec<Unit>,
    rates: Vec<Rate>,
    labels: Vec<Label>,
    records: Vec<Record>,
    activities: Vec<Activity>,
    links: Vec<Link>,
    schedules: Vec<Schedule>,
    expected: Expected,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Account {
    id: String,
    name: String,
    kind: String,
    unit: String,
    archived: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Unit {
    code: String,
    kind: String,
    decimal_places: u8,
    include_in_net_worth: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rate {
    from: String,
    to: String,
    rate: String,
    source: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Label {
    id: String,
    name: String,
    starts_on: Option<String>,
    ends_on: Option<String>,
    archived: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    id: String,
    activities: Vec<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Activity {
    id: String,
    record_id: String,
    account_id: String,
    #[serde(rename = "type")]
    activity_type: String,
    amount: String,
    unit: String,
    status: String,
    source_id: String,
    occurred_at: Option<String>,
    #[serde(default)]
    needs_review: bool,
    #[serde(default)]
    splits: Vec<Split>,
    #[serde(default)]
    label_ids: Vec<String>,
}

#[derive(Clone, Deserialize)]
struct Split {
    category: String,
    amount: String,
}

#[derive(Deserialize)]
struct Link {
    id: String,
    from: String,
    to: String,
    #[serde(rename = "type")]
    relationship_type: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Schedule {
    id: String,
    frequency: String,
    amount: String,
    skipped: Vec<String>,
    terminated_on: Option<String>,
    predecessor_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Expected {
    record_count: usize,
    activity_count: usize,
    linked_transfer_record_count: usize,
    missing_conversions: Vec<String>,
    duplicate_source_creates: usize,
    economically_equal_distinct_creates: usize,
    split_totals: HashMap<String, String>,
    posted_native_balances: HashMap<String, String>,
    report_facts: ReportFacts,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportFacts {
    gross_spend_cad: String,
    refunds_cad: String,
    net_spend_cad: String,
    income_cad: String,
    saving_cad: String,
}

fn tier_a() -> Fixture {
    serde_json::from_str(TIER_A).expect("valid Tier A fixture")
}

fn build_tier_b() -> Fixture {
    let template = tier_a();
    let accounts = template.accounts.clone();
    let activities = (0..120)
        .map(|index| {
            let account = &accounts[index % accounts.len()];
            Activity {
                id: format!("tier-b-activity-{index:03}"),
                record_id: format!("tier-b-record-{index:03}"),
                account_id: account.id.clone(),
                activity_type: if index % 5 == 0 {
                    "DEPOSIT"
                } else {
                    "WITHDRAWAL"
                }
                .into(),
                amount: format!("{}.{}", 10 + index, index % 100),
                unit: account.unit.clone(),
                status: "POSTED".into(),
                source_id: format!("tier-b-source-{index:03}"),
                occurred_at: Some(format!(
                    "2026-{:02}-{:02}T12:00:00Z",
                    index % 6 + 1,
                    index % 28 + 1
                )),
                needs_review: index % 29 == 0,
                splits: Vec::new(),
                label_ids: if index % 7 == 0 {
                    vec!["label-daily".into(), "label-sample-trip".into()]
                } else {
                    Vec::new()
                },
            }
        })
        .collect::<Vec<_>>();
    let records = activities
        .iter()
        .map(|activity| Record {
            id: activity.record_id.clone(),
            activities: vec![activity.id.clone()],
        })
        .collect();
    Fixture {
        id: "tier-b-representative-household".into(),
        accounts,
        units: template.units,
        rates: template.rates,
        labels: template.labels,
        records,
        activities,
        links: Vec::new(),
        schedules: template.schedules,
        expected: Expected {
            record_count: 120,
            activity_count: 120,
            linked_transfer_record_count: 0,
            missing_conversions: vec!["POINT".into()],
            duplicate_source_creates: 120,
            economically_equal_distinct_creates: 120,
            split_totals: HashMap::new(),
            posted_native_balances: HashMap::new(),
            report_facts: ReportFacts {
                gross_spend_cad: "0".into(),
                refunds_cad: "0".into(),
                net_spend_cad: "0".into(),
                income_cad: "0".into(),
                saving_cad: "0".into(),
            },
        },
    }
}

#[test]
fn manifest_covers_every_required_behavior() {
    let manifest: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
    let scenarios = manifest["tiers"]["A"]["scenarios"].as_object().unwrap();
    let required = [
        "accounts-and-units",
        "simple-expense",
        "simple-income",
        "credit-card-purchase-and-payment",
        "internal-transfer",
        "cash-to-investment-saving",
        "cross-currency-transfer",
        "fee-and-discount",
        "reward-and-refund",
        "refund-link",
        "reimbursement-and-repayment",
        "split-category",
        "composite-record",
        "opening-and-adjustment",
        "lifecycle-states",
        "unbounded-bounded-overlapping-labels",
        "prepayment-outside-bounds",
        "archived-label",
        "recurrence",
        "missing-fx",
        "duplicate-source-identity",
        "economic-equality-distinct-source",
    ];
    for scenario in required {
        assert!(
            scenarios.contains_key(scenario),
            "missing scenario {scenario}"
        );
    }
}

#[test]
fn tier_a_has_exact_reconciled_invariants() {
    let fixture = tier_a();
    assert_eq!(fixture.id, "tier-a-canonical");
    assert_eq!(fixture.records.len(), fixture.expected.record_count);
    assert_eq!(fixture.activities.len(), fixture.expected.activity_count);

    let account_ids = fixture
        .accounts
        .iter()
        .map(|account| account.id.as_str())
        .collect::<HashSet<_>>();
    let unit_codes = fixture
        .units
        .iter()
        .map(|unit| unit.code.as_str())
        .collect::<HashSet<_>>();
    assert!(fixture
        .accounts
        .iter()
        .all(|account| { !account.name.is_empty() && unit_codes.contains(account.unit.as_str()) }));
    assert!(fixture.units.iter().all(|unit| {
        matches!(unit.kind.as_str(), "fiat" | "custom_currency" | "reward")
            && unit.decimal_places <= 8
            && (unit.kind == "fiat" || !unit.include_in_net_worth)
    }));
    assert!(fixture.rates.iter().all(|rate| {
        unit_codes.contains(rate.from.as_str())
            && unit_codes.contains(rate.to.as_str())
            && matches!(rate.source.as_str(), "market" | "manual" | "import")
    }));
    assert!(fixture
        .labels
        .iter()
        .all(|label| !label.id.is_empty() && !label.name.is_empty()));

    let activity_ids = fixture
        .activities
        .iter()
        .map(|a| a.id.as_str())
        .collect::<HashSet<_>>();
    let mut memberships = HashMap::<&str, usize>::new();
    for record in &fixture.records {
        assert!(!record.activities.is_empty(), "empty record {}", record.id);
        for activity_id in &record.activities {
            assert!(activity_ids.contains(activity_id.as_str()));
            *memberships.entry(activity_id).or_default() += 1;
        }
    }
    assert!(fixture
        .activities
        .iter()
        .all(|activity| memberships.get(activity.id.as_str()) == Some(&1)));
    assert!(fixture.activities.iter().all(|activity| {
        account_ids.contains(activity.account_id.as_str())
            && unit_codes.contains(activity.unit.as_str())
            && matches!(activity.status.as_str(), "POSTED" | "PENDING" | "VOID")
    }));
    assert!(fixture
        .activities
        .iter()
        .any(|activity| activity.occurred_at.is_some()));

    for (activity_id, expected_total) in &fixture.expected.split_totals {
        let activity = fixture
            .activities
            .iter()
            .find(|a| &a.id == activity_id)
            .unwrap();
        let total = activity
            .splits
            .iter()
            .map(|split| split.amount.parse::<Decimal>().unwrap())
            .sum::<Decimal>();
        assert_eq!(total, expected_total.parse::<Decimal>().unwrap());
        assert_eq!(total, activity.amount.parse::<Decimal>().unwrap());
        assert!(activity
            .splits
            .iter()
            .all(|split| !split.category.is_empty()));
    }

    let transfer_records = fixture
        .records
        .iter()
        .filter(|record| {
            record.activities.len() == 2
                && record.activities.iter().all(|id| {
                    fixture
                        .activities
                        .iter()
                        .find(|a| &a.id == id)
                        .unwrap()
                        .activity_type
                        .starts_with("TRANSFER_")
                })
        })
        .count();
    assert_eq!(
        transfer_records,
        fixture.expected.linked_transfer_record_count
    );
    assert!(fixture
        .expected
        .missing_conversions
        .contains(&"POINT".to_string()));
    assert!(fixture
        .rates
        .iter()
        .all(|rate| rate.rate.parse::<Decimal>().unwrap() > Decimal::ZERO));
    assert!(fixture
        .links
        .iter()
        .any(|link| link.relationship_type == "refund_of"));
    let record_ids = fixture
        .records
        .iter()
        .map(|record| record.id.as_str())
        .collect::<HashSet<_>>();
    assert!(fixture.links.iter().all(|link| {
        !link.id.is_empty()
            && record_ids.contains(link.from.as_str())
            && record_ids.contains(link.to.as_str())
    }));
    assert!(fixture
        .schedules
        .iter()
        .any(|schedule| !schedule.skipped.is_empty()));
    assert!(fixture
        .schedules
        .iter()
        .any(|schedule| schedule.predecessor_id.is_some()));
    assert!(fixture.schedules.iter().all(|schedule| {
        !schedule.id.is_empty()
            && matches!(
                schedule.frequency.as_str(),
                "weekly" | "monthly" | "month_end"
            )
            && schedule.amount.parse::<Decimal>().is_ok()
    }));
    assert!(fixture
        .schedules
        .iter()
        .any(|schedule| schedule.terminated_on.is_some()));
    assert!(fixture
        .labels
        .iter()
        .any(|label| label.starts_on.is_none() && label.ends_on.is_none()));
    assert!(fixture
        .labels
        .iter()
        .any(|label| label.starts_on.is_some() && label.ends_on.is_some()));
    assert!(fixture.labels.iter().any(|label| label.archived));
    assert!(fixture
        .activities
        .iter()
        .any(|activity| activity.label_ids.len() > 1));
    assert!(fixture
        .activities
        .iter()
        .any(|activity| activity.needs_review));

    let mut balances = HashMap::<String, Decimal>::new();
    for activity in fixture
        .activities
        .iter()
        .filter(|activity| activity.status == "POSTED")
    {
        let amount = activity.amount.parse::<Decimal>().unwrap();
        let signed = match activity.activity_type.as_str() {
            "DEPOSIT" | "TRANSFER_IN" | "CREDIT" | "ADJUSTMENT" => amount,
            "WITHDRAWAL" | "TRANSFER_OUT" | "BUY" | "FEE" => -amount,
            value => panic!("fixture activity type has no balance rule: {value}"),
        };
        *balances.entry(activity.account_id.clone()).or_default() += signed;
    }
    for (account_id, expected) in &fixture.expected.posted_native_balances {
        assert_eq!(balances[account_id], expected.parse::<Decimal>().unwrap());
    }
    let facts = &fixture.expected.report_facts;
    assert_eq!(
        facts.gross_spend_cad.parse::<Decimal>().unwrap()
            - facts.refunds_cad.parse::<Decimal>().unwrap(),
        facts.net_spend_cad.parse::<Decimal>().unwrap()
    );
    assert_eq!(
        facts.income_cad.parse::<Decimal>().unwrap(),
        Decimal::new(2400, 0)
    );
    assert_eq!(
        facts.saving_cad.parse::<Decimal>().unwrap(),
        Decimal::new(300, 0)
    );

    let grocery = fixture
        .activities
        .iter()
        .find(|activity| activity.id == "activity-grocery")
        .unwrap();
    let duplicate_attempt = [grocery.clone(), grocery.clone()];
    let duplicate_creates = duplicate_attempt
        .iter()
        .map(|activity| activity.source_id.as_str())
        .collect::<HashSet<_>>()
        .len();
    assert_eq!(duplicate_creates, fixture.expected.duplicate_source_creates);

    let economically_equal = fixture
        .activities
        .iter()
        .filter(|activity| {
            matches!(
                activity.id.as_str(),
                "activity-equal-a" | "activity-equal-b"
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(economically_equal[0].amount, economically_equal[1].amount);
    assert_ne!(
        economically_equal[0].source_id,
        economically_equal[1].source_id
    );
    assert_eq!(
        economically_equal.len(),
        fixture.expected.economically_equal_distinct_creates
    );
}

#[test]
fn tier_b_is_deterministic_readable_and_within_size_contract() {
    let first = build_tier_b();
    let second = build_tier_b();
    assert_eq!(first.activities.len(), 120);
    assert!((100..=250).contains(&first.activities.len()));
    assert_eq!(first.activities[0].id, second.activities[0].id);
    assert_eq!(
        first.activities[119].source_id,
        second.activities[119].source_id
    );
    assert_eq!(first.accounts.len(), 6);
    assert!(first
        .accounts
        .iter()
        .any(|account| account.kind == "credit_card"));
    assert!(first
        .accounts
        .iter()
        .any(|account| account.kind == "brokerage"));
    assert!(first.accounts.iter().any(|account| account.unit == "POINT"));
    assert!(first.accounts.iter().any(|account| account.archived));
}
