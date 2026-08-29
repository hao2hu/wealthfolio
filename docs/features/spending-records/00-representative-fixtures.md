# Step 0: Representative Spending Fixtures

Status: Implemented; later slices are progressively adopting the fixtures  
Depends on: None  
Blocks: All later steps

## Objective

Create small, readable datasets that represent the important shapes found in
real spending data. These fixtures are the primary development and automated
test inputs. The full Moze export is not an implementation fixture.

This prevents correctness work from being hidden inside thousands of records and
makes failures explainable at the level of one scenario.

## Fixture tiers

### Tier A: focused scenarios

Each scenario contains the minimum accounts and records needed to validate one
behavior, normally 2-15 Activities. Scenarios are independent and have explicit
expected balances and report output.

### Tier B: representative household

A synthetic dataset of roughly 100-250 Activities combines the focused scenarios
across several months. It validates interactions, pagination, report grouping,
AI query output, and basic performance without becoming difficult to inspect
manually.

### Tier C: private local reconciliation

The complete Moze Realm and CSV exports remain under ignored `moze_data/` and
are used only after the importer passes Tier A and Tier B. Tier C output is an
aggregate reconciliation report; it is not committed.

## Required scenario coverage

### Accounts and units

- Cash account in the reporting currency
- Cash account in a foreign fiat currency
- Credit-card liability account
- Investment/brokerage account used as a transfer destination
- Custom-currency or reward-unit account
- Archived account referenced by historical records

### Record shapes

- Simple expense
- Simple income
- Credit-card purchase and neutral card payment
- Internal cash transfer
- Cash-to-investment transfer classified as saving
- Cross-currency transfer with explicit rate
- Fee and discount
- Reward and refund
- Refund linked to an original purchase
- Reimbursement/receivable with repayment
- Split-category Activity whose allocations reconcile exactly
- Composite SpendingRecord with multiple Activities
- Composite record using two accounts or units
- Opening balance and balance adjustment
- Pending, posted, void, and needs-review states

### Labels

- Unbounded label such as `Daily`
- Bounded label such as `Sample Trip`
- Multiple labels on one Activity
- Label attached to a prepayment outside its optional date bounds
- Archived label retained on historical data

### Schedules

- Monthly fixed amount
- Weekly schedule
- Month-end schedule
- One skipped occurrence
- One edited occurrence
- “Edit this and future” successor schedule
- Terminated schedule with preserved history

### Reporting and data quality

- Uncategorized Activity
- Missing FX conversion
- Partially labeled composite record
- Overlapping labels
- Duplicate import attempt with the same source identity
- Two economically identical records with distinct source IDs

## Fixture format

Fixtures should be domain-level JSON or builders owned by the relevant crate,
not raw copies of a provider database. Every scenario includes:

```text
scenario metadata
accounts
units and rates
spending records
activities
category allocations
labels and assignments
record relationships
schedules and occurrences
expected balances
expected report facts
expected warnings/coverage
```

Stable human-readable IDs such as `acct-card`, `record-grocery`, and
`activity-transfer-out` are preferred in fixtures.

## Producing representative data

1. Inventory the private source by schema and aggregate counts only.
2. Select behavioral shapes through stratified sampling, not random sampling.
3. Recreate those shapes synthetically with invented names, IDs, amounts, and
   dates.
4. Preserve relationship cardinality and edge cases, not personal values.
5. Write expected results before connecting the scenario to an importer.
6. Use the private source only to check whether a relevant shape was missed.

No photograph, merchant history, account suffix, free-text note, person name, or
real identifier may enter a committed fixture.

## Golden expectations

Each fixture should state exact expectations for applicable layers:

- account balance effects by native unit;
- number of SpendingRecords versus Activities;
- valid and invalid relationship counts;
- category reconciliation;
- label membership;
- gross spend, refunds, net spend, income, saving, and neutral movement;
- converted totals and missing-conversion coverage;
- generated schedule occurrences;
- importer create/skip/update/error counts;
- AI/query DTO shape.

## Implementation outline

- [x] Add a spending fixture builder shared by spending integration tests.
- [x] Store Tier A input and the deterministic Tier B builder under a dedicated
      fixture directory.
- [x] Add a fixture manifest documenting the behavior covered by each scenario.
- [x] Provide deterministic clocks, IDs, timezone, and FX rates.
- [x] Add a command that validates fixture invariants and golden outputs:
      `cargo test -p wealthfolio-spending --test representative_fixtures`.
- [x] Keep local Tier C reconciliation input and output outside version control.

The transport fixtures additionally pin a representative mixed-unit composite
record and a shared unit/valuation, bounded-label, schedule, and semantic-query
surface across desktop and web without containing private source values.

## Acceptance criteria

- [x] A manifest maps every required scenario above to at least one fixture.
- [x] Tier A scenarios are independently runnable and readable without the Moze
      database.
- [x] Tier B contains between 100 and 250 Activities and exercises every target
      account type and unit kind.
- [x] Every fixture uses invented identifiers, account names, merchants, notes,
      amounts, and dates.
- [x] Expected balances, record counts, Activity counts, and report totals are
      asserted exactly.
- [x] At least one fixture proves that duplicate import detection uses source
      identity rather than economic-field equality.
- [x] At least one fixture proves that missing FX is reported rather than
      converted to zero.
- [x] At least one fixture contains a parent record with multiple child
      Activities.
- [x] At least one fixture contains a linked refund and a transfer pair.
- [x] Running the fixture suite requires no file under `moze_data/`.
- [x] A repository scan confirms no file below `moze_data/` is tracked.
- [x] The fixture validation command is CI-safe and passes locally.

## Exit condition

Step 0 is complete when later feature tests can be written entirely against Tier
A and Tier B data, with the private dataset needed only for final
reconciliation.
