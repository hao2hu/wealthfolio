# Step 1: Canonical Spending Records and Relationships

Status: Slices 1A through 1E implemented; acceptance hardening in progress  
Depends on: [Representative fixtures](./00-representative-fixtures.md)

## Objective

Represent what a person considers one transaction without replacing
Wealthfolio's existing Activity model. A SpendingRecord groups one or more
balance-affecting Activities and provides shared human context.

## Domain boundary

### SpendingRecord

The parent, human-understood transaction. It owns shared context such as title,
merchant, memo, occurrence time, and source identity. It does not directly
change an account balance.

### Activity

The existing core economic fact. Each Activity affects one account in one native
unit and remains the input to balance, net-worth, and investment calculations.

### Category allocation

The reporting breakdown of one Activity. Existing spending splits remain the
starting implementation and must sum to the Activity's allocatable amount.

### Record relationship

A typed edge between two SpendingRecords, used for relationships that are not
parent/child composition.

## Implementation review decisions

Reviewing this design against the existing Spending module exposed several
sequencing constraints:

- Canonical record identity must land before transfer grouping, merchants, or
  relationships. Otherwise failures cannot be attributed to one concern.
- Backfill starts one Activity per record. Existing `source_group_id` data is
  not sufficient by itself to group transfers because malformed and partial
  groups already have explicit handling in the Activity layer.
- Backfill copies `Activity.notes` into `original_description`, not `title`. The
  current product treats notes as imported payee/description text, so silently
  promoting it to a user-authored title would lose provenance.
- `title` is optional. Read models fall back to the child Activity description
  until a user/importer explicitly supplies shared record context.
- Source identity includes `source_scope`; for legacy Activity backfill this is
  the account ID. A uniqueness constraint is deferred until legacy duplicates
  have been audited, because aborting an application migration is worse than
  surfacing duplicates for review.
- Membership uses `activity_id` as its stable primary key. This enforces that an
  Activity belongs to at most one record and gives future sync a stable entity
  ID.
- The canonical tables remain behind the existing Activity UI until lifecycle
  repair and device sync are implemented. Introducing a second editable UI too
  early would allow the two models to diverge.

## Delivery slices

| Slice | Scope                                                                             | Exit evidence                                                      |
| ----- | --------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| 1A    | Parent record, Activity membership, validation, deterministic one-to-one backfill | Migration and repository tests; no Activity economics changed      |
| 1B    | Lifecycle repair after Activity create/update/delete; record-aware read DTOs      | New spending Activities acquire records without manual maintenance |
| 1C    | Deterministic valid-transfer grouping and composite editing                       | Transfer/composite representative contracts pass                   |
| 1D    | Merchant normalization and typed record links                                     | Refund/reimbursement and reversible merchant tests pass            |
| 1E    | Device sync, desktop/web APIs, and record-level UI                                | Cross-device round trip and desktop/web contract/UI checks pass    |

Slices are internal rollout boundaries, not separate user-facing models.

## Proposed persisted concepts

```text
spending_records
- id
- title                     optional
- merchant_id              optional
- original_description     optional
- memo                     optional
- occurred_at
- source_system            optional
- source_scope             optional
- source_record_id         optional
- import_run_id            optional
- review_state
- created_at / updated_at

spending_record_activities
- activity_id              stable primary key
- record_id
- role
- sort_order

spending_merchants
- id
- canonical_name
- default_category_id      optional
- created_at / updated_at

spending_merchant_aliases
- merchant_id
- normalized_alias
- source

spending_record_links
- from_record_id
- to_record_id
- relationship_type
- source
- created_at
```

Candidate Activity roles include `payment`, `receipt`, `fee`, `discount`,
`reward`, `receivable`, `payable`, `transfer_out`, and `transfer_in`. Roles are
a closed, versioned set and must not replace Activity type semantics.

Initial record relationship types are:

- `refund_of`
- `reimbursement_of`
- `repayment_of`
- `adjustment_of`

Transfer legs belong to the same parent SpendingRecord. Existing
`source_group_id` remains populated for compatibility and validation.

## Amount and count semantics

- A SpendingRecord has no unconditional scalar total because child Activities
  may use different units or flow directions.
- Native totals are grouped by unit.
- A reporting total exists only after explicit conversion into a requested
  reporting unit.
- `transaction_count` means distinct SpendingRecords.
- `activity_count` means account-affecting child Activities.
- Refund and transfer reporting follows typed roles/links and the established
  spending cash-flow classifier.

## Merchant and description semantics

The imported/provider description is preserved verbatim in
`original_description`. Human title, canonical merchant, and memo are distinct.
Merchant normalization never deletes or overwrites the original description.

AI or rules may propose merchant aliases and canonical merchants through the
existing draft/review/commit pattern.

## Compatibility and backfill

- Backfill every in-scope spending Activity into a one-Activity SpendingRecord.
- In a later slice, group valid transfer pairs into one SpendingRecord where
  this can be done deterministically.
- Do not group records by matching amount/date/description alone.
- Preserve Activity IDs and calculation inputs.
- Retain existing Activity splits and taxonomy assignments.
- Keep investment-only Activities outside the spending record surface unless a
  spending relationship explicitly requires them, such as a cash-to-brokerage
  transfer.

## Implementation outline

- [x] Add core spending record models, repository traits, and services.
- [x] Add the initial SQLite migration and repository.
- [x] Add deterministic, idempotent one-to-one backfill.
- [x] Repair membership after Activity lifecycle changes.
- [x] Add record context and explicit transaction/Activity counts to spending
      read DTOs.
- [x] Group only transfer pairs accepted by the existing transfer resolver.
- [x] Add reversible merchant identity, aliases, and typed record links.
- [x] Extend desktop and web adapters with equivalent record APIs.
- [x] Add record-aware list UI while retaining Activity identity and counts.
- [x] Add sync entities for records, memberships, merchants, aliases, and links.
- [x] Adapt spending search results to distinguish record and Activity counts.

Snapshot export/restore has a fresh-database canonical-graph fixture covering
imported source identity, raw descriptions, merchant aliases, record
memberships, and a typed refund link. Restore merges the deterministic record
and membership placeholders created by Activity lifecycle triggers, preventing
duplicate-key failures or orphaned sidecar rows.

The backfill migration regression also verifies that account, type, amount, and
native currency inputs for both spending and investment Activities are byte-for-
byte unchanged. Existing balance, holdings, valuation, and net-worth suites run
against the same Activity calculation path.

Desktop and web deserialize the same versioned representative composite-record
fixture, including source identity, review state, and payment/reward membership.
The web adapter contract additionally verifies the exact REST body and the
versioned semantic request; both transports delegate to the same Rust services.
The external migration plan promotes only recognized refund edges to typed,
review-required link candidates. Unknown target kinds, missing target records,
and unmapped relationship fields remain explicit unresolved review items.

## Acceptance criteria

- [x] Every backfilled spending Activity belongs to exactly one SpendingRecord.
- [x] Every SpendingRecord contains at least one Activity.
- [x] A simple purchase displays as one record with one Activity.
- [x] A valid transfer displays as one record with two Activities and remains
      neutral in spending totals.
- [x] A representative composite payment displays as one record with multiple
      accounts or units.
- [x] Existing category splits continue to reconcile and report correctly.
- [x] A linked refund reduces net spending without modifying the original
      Activity.
- [x] Record totals are unavailable, rather than guessed, when required unit
      conversion is missing.
- [x] APIs and UI distinguish `transactionCount` from `activityCount`.
- [x] Backfill is idempotent and does not group economically identical but
      independently sourced records.
- [x] Core balance, holdings, and net-worth results are unchanged by the
      introduction of parent records.
- [x] Original imported descriptions and source IDs survive create, update,
      export, and sync round trips.
- [x] Merchant normalization retains the raw description and is reversible.
- [x] Invalid or ambiguous parent/relationship mappings are marked for review,
      not silently committed.
- [x] Desktop and web pass the same representative-record contract tests.
- [x] New entities round-trip through device sync without orphaned membership or
      link rows.

## Non-goals

- Full double-entry accounting
- Replacing the core Activity compiler
- Item-level receipt inventory
- Automatic relationship inference without review
