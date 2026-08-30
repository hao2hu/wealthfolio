# Step 6: Moze Import and Migration

Status: Generic import provenance, Realm mapping, and representative private
reconciliation implemented

Depends on: Steps 0-5

## Objective

Import Moze data into Wealthfolio's canonical spending model through an adapter.
Moze identifiers and relationships are source evidence; they do not become the
Wealthfolio domain design.

## Development data policy

The importer is developed in this order:

1. Hand-authored structural fixtures for individual mapping behaviors.
2. Synthetic representative household fixture covering combined behavior.
3. Small anonymized local samples when a Realm behavior cannot be understood
   from schema/aggregate inspection.
4. Full private dataset only for final local dry-run and reconciliation.

The complete CSV, Realm database, media, extracted values, and reconciliation
details remain ignored and uncommitted. Automated tests never require them.

## Import architecture

```text
Moze Realm / CSV
      ↓
Source extractor
      ↓
Versioned neutral import bundle
      ↓
Mapping + validation
      ↓
Reviewable import plan
      ↓
Wealthfolio-compatible CSV files + import manifest
      ↓
Existing Wealthfolio import workflow
      ↓
Reconciliation report
```

The neutral bundle separates Realm access from Wealthfolio services. This is
important because the current local Realm inspector is macOS-specific, while the
Wealthfolio importer and validation logic should remain portable.

The Moze extractor/converter is a standalone tool under `tools/`; it is not a
runtime dependency, screen, or Moze-specific write path inside Wealthfolio. It
never writes the Wealthfolio database. Its primary output is bounded, reviewable
CSV accepted by the existing Activity import workflow plus a local manifest
explaining account selection, mappings, warnings, and unsupported relationships.
Generic import fields may be added to Wealthfolio where needed, but they must
not mention or depend on Moze.

## Source preference

- Realm is preferred when relationships or stable IDs are required.
- CSV may be used for readable field validation and as a fallback for simple
  records.
- CSV must disclose that it cannot preserve relationships such as transfers,
  recurring schedules, installments, repayments, and composite records.
- Realm and CSV rows may be correlated, but equality of economic fields is not
  treated as identity.

## Neutral bundle

The extractor emits versioned, source-oriented entities such as:

```text
accounts
units and valuations
records
record relationships
composite memberships
categories and allocations
labels and assignments
schedules and generated occurrences
merchants/raw descriptions
attachments manifest (metadata only unless explicitly supported)
```

The bundle preserves source IDs and raw values. Mapping into Wealthfolio types
happens in a separate layer with explicit warnings.

## Target mapping

- Moze account → Wealthfolio account
- Moze record parent/children → SpendingRecord and Activities
- Moze transfer → one SpendingRecord with paired transfer Activities
- Moze multi-category record → parent record plus applicable Activities and
  category allocations
- Moze Project/Tag/bounded context → unified labels
- Moze recurring definition/generated record → schedule and occurrence
- Moze currency/custom currency → registered unit and imported valuation
- Moze refund/repayment/reward relationships → typed record links/roles
- Moze budget → skipped with an explicit reason

Unknown enum values and overloaded relationships such as `relatedID` require
validated mapping evidence. They are never interpreted solely from field names.

## Import workflow

### Analyze

Read schema/version, count source entities, detect unsupported features, and
produce no writes.

### Map

Resolve accounts, units, categories, and labels. Show creates, matches,
conflicts, and skipped entities.

### Validate

Validate relationship integrity, allocation sums, unit paths, schedule rules,
source identity, and target account capabilities.

### Preview

Produce a bounded review plan and aggregate reconciliation. Sensitive values are
shown only in the local interactive preview, never logs.

### Commit

Import the generated CSV through Wealthfolio's existing preview/check/commit
workflow. Persist import-run identity and per-source idempotency keys through
that generic workflow. The converter itself has no target-database access.

### Reconcile

Compare source/target counts, native account effects, relationship counts,
schedule occurrences, labels, warnings, and skipped data.

## Idempotency and duplicate policy

- Primary identity is `(source_system, source_record_id, source_scope)`.
- A repeated import of the same source updates or skips according to the
  explicit import plan; it does not create duplicates.
- Economically identical records with different source IDs remain distinct.
- Records lacking stable source IDs receive a deterministic import key that
  includes row occurrence, not only economic-field equality.
- Import-run IDs allow audit and recovery.

## Rollout gates

1. Structural fixture mappings pass.
2. Representative Tier B import and reconciliation pass.
3. Importing the same fixture twice is idempotent.
4. Corrupted and unsupported fixture variants fail safely.
5. A small local anonymized pilot produces an explainable plan.
6. Only then run a full private dry-run.
7. Require explicit confirmation before the full commit.

## Implementation outline

- Stabilize the Realm inspector's schema/aggregate inventory functions.
- Define and version the neutral import bundle.
- Implement extractors without target-domain writes.
- Implement pure mapping/validation against representative fixtures.
- Emit Wealthfolio-compatible CSV and a local review/reconciliation manifest.
- Extend only the generic existing importer for canonical source/group fields
  that cannot yet survive CSV import.
- Commit through the existing Wealthfolio import workflow with import-run audit.
- Add local full-dataset dry-run tooling and redacted aggregate output.

## Implemented representative slice

- `tools/moze-migration` is an independent Rust CLI with no SQLite or
  Wealthfolio crate dependency. It cannot open or write the target database.
- Representative mode is the default (48 rows); `--all` is required for full
  conversion. Sampling retains each source type and every dated unit example,
  then prefers account diversity and dated records.
- `fixtures/representative-moze.csv` covers the observed Moze CSV types without
  using private data. `fixtures/neutral-bundle-v1.json` covers accounts, custom
  units/valuation, composites, transfers, refunds, labels, recurrence, and the
  explicit budget skip in a Realm-capable neutral shape.
- The CLI emits one Wealthfolio-compatible Activity CSV per selected source
  account plus `manifest.json`. Import remains an explicit use of the existing
  account Activity CSV preview/commit flow. Per-account files omit the redundant
  `Account` column so the wizard uses its explicitly selected destination
  account rather than requiring row-level account mappings.
- Local date/time is converted to RFC3339 UTC with the confirmed cutover policy:
  dates before 2021-08-18 use UTC+8 (`Asia/Taipei`), while dates on or after the
  cutover use `America/Vancouver`. The CSV converter exposes all three policy
  values for review and records them in its manifest.
- Undated CSV opening balances require an explicit `--opening-date`; zero values
  are omitted. Realm account `originalAmount` values instead use the account
  creation timestamp. Non-zero values become account-aware deposit/withdrawal
  Activities with subtype `OPENING_BALANCE`, a review note, and a stable
  account-scoped source ID. The balanced representative Realm sample contains
  five such balances and no non-zero balance without a creation timestamp.
- The CSV-only converter emits a deterministic `moze-csv-line-N` source ID and
  repeats it in the comment for audit. It distinguishes repeated economic rows
  and makes re-import previews stable, but it is tied to CSV row position and is
  not a substitute for Realm stable IDs.
- The generic Activity CSV importer now accepts `SourceSystem`,
  `SourceRecordId`, and `TransferGroupId`. Source systems are safely namespaced
  as `CSV:<SOURCE>`, stable IDs are scoped to the destination account for
  idempotency, and an explicit transfer group accepts one pending account-scoped
  leg or exactly one incoming/outgoing pair. These fields are source-agnostic
  application capabilities rather than a Moze-specific import path.
- Batch import preserves a valid explicit transfer group and canonicalizes its
  two Activities into one SpendingRecord. A second import using the same stable
  source IDs is rejected as duplicate even if mutable economic fields differ.
- CSV manifests explicitly flag relationship, category allocation, label,
  schedule, composite, and Realm-ID loss. Output directories must be empty, so
  reruns cannot silently mix stale and new plans.
- The macOS-only `tools/moze-realm-inspector` still opens only a temporary copy
  of the supplied Realm. Its explicit `--extract-neutral FILE --limit N` mode
  writes a version 1 local bundle and refuses to overwrite an existing file.
  Normal schema/usage inspection continues to print no record values.
- Representative Realm selection is deterministic and stratified across raw
  record/event/happen types, spending account groups, relationship fields, and
  important flags. The requested limit is a balanced filler target after
  structural coverage, not a hard cap. Reward currencies share a Points stratum,
  with at most three distinct reward-unit examples, so repeated point activity
  cannot dominate the sample. The selected records are expanded with direct
  targets, transfer counterparts, up to two schedule occurrences, and at most
  two related-group examples. Expansion is capped at 256 records and discloses
  truncation.
- The neutral bundle preserves stable record/entity IDs, raw integer enums,
  decimal strings, timestamps, account/unit/classification/project/target links,
  raw relationship fields, transfer endpoints, conversions, tags, and matching
  periods. It does not assign meanings to undocumented enum values or unknown
  identifiers.
- `tools/moze-migration --neutral-input` is a separate, portable validation
  stage. It checks entity/source-ID uniqueness, required reference closure,
  transfer endpoints, record-edge evidence, and exact monetary/rate strings,
  then writes `neutral-review.json`. It cannot access a Realm or Wealthfolio
  database.
- Optional explicit allocation groups use exact Decimal validation. They must
  reference included records/categories, contain non-negative lines, and sum
  exactly to their source-provided expected total. The Realm extractor omits
  allocation evidence until its source semantics are understood rather than
  guessing from relationship fields or economically similar records.
- Optional `--evidence-csv` correlation uses only unique exact fingerprints and
  emits an aggregate raw-Realm-type to CSV-type count matrix. Fingerprints omit
  source type and identifiers. They are mapping evidence only and are never used
  as duplicate or source identity.
- An explicit version 1 mapping file can now map a structurally valid neutral
  bundle to the same generic Activity CSV format. The synthetic mapping fixture
  emits stable Realm record IDs, uses the included transfer entity ID for both
  transfer legs, skips event-definition rows, and lists projects,
  classifications, tags, and relationship edges as follow-up counts. Reviewed
  classification mappings now emit category assignments against Wealthfolio's
  existing `spending_categories` taxonomy; they are applied only after resolving
  the imported Activity by stable source identity. It never opens a Wealthfolio
  database and cannot bypass the existing preview.
- The mapper also emits `follow-up-plan.json`. Referenced currencies retain
  their source code, display metadata, raw precision evidence, and stable source
  identity as review-required unit candidates. Currency conversions retain exact
  rates as review-required valuation candidates; direction and a missing
  `effectiveAt` must be confirmed before using Wealthfolio's existing unit
  endpoints. No Moze enum is silently treated as a Wealthfolio unit kind or
  precision. Projects and direct record tags become unified-label proposals with
  stable source identity and exact imported Activity source IDs. Non-record tag
  relationships remain unresolved rather than being guessed. Event definitions
  become schedule candidates that retain raw period evidence and remain
  review-required until recurrence enums, timezone, destination account, and
  occurrence-link policy are confirmed. The plan references the existing
  unit/valuation/label/assignment/schedule HTTP contracts; it does not introduce
  a Moze-specific application endpoint or perform writes.
- `pre-import-review.json` includes an explicit pre-commit entity summary for
  imported, matched, planned, skipped, unsupported, ambiguous, and failed
  states. Imported and matched remain zero until the existing Wealthfolio
  preview/commit reports target state; the external converter does not invent
  those results. Re-running the representative mapping in separate directories
  produces byte-identical CSV and review artifacts.
- The mapper emits `reconciliation-input-template.json` for recording the
  aggregate result returned by each existing Activity import plus reviewed
  outcomes for accounts, units, valuations, links, labels, assignments,
  schedules, and ambiguous relationships. A separate `--reconciliation-input`
  mode validates exact expected counts and emits an aggregate-only
  `reconciliation-report.json`; missing outcomes, inconsistent totals, and
  failed transactions that claim inserted rows cannot be marked ready. It does
  not inspect the Wealthfolio database or accept raw transaction values.
- Included `refundID` edges become typed, review-required `refund_of`
  candidates. Unknown target kinds, missing target records, and relationship
  fields without an explicit type mapping remain unresolved; transfer entities
  stay on the CSV `TransferGroupId` path rather than becoming duplicate links.
- A browser E2E imports synthetic Realm-style transfer legs through two separate
  CASH-account CSV sessions, verifies that they form one canonical two-Activity
  SpendingRecord, and confirms that retrying a stable source ID creates no third
  Activity. The fixture also proves that event definitions and unmapped raw
  types are reported as skips rather than postings.
- Each existing Activity CSV commit inserts its non-duplicate rows and transfer
  canonicalization in one SQLite writer transaction. A failed batch records a
  failed import run; successful prior account files remain identifiable by their
  own import runs, and stable source identities make retry skip committed rows
  instead of creating an unknown partial duplicate set.

The first private representative dry-run parsed all 14,413 exported rows. It
confirmed all 12 observed record types were recognized and exposed an early
sampler bias toward 111 undated opening-balance rows; the sampler now retains a
single opening-balance policy case and prioritizes dated examples. Private CSV
outputs and values remain ignored under `tools/moze-migration/output/`. The
synthetic generated CSV was also submitted to Wealthfolio's real web CSV parser:
all required headers were detected, four rows parsed, and zero parse errors were
returned for the checked account file.

The first ignored Realm representative run selected 48 seeds and expanded to 60
records without reaching its 256-record cap. Its bundle included 23 referenced
accounts and 12 units, but exposed excessive repetition among points programs.
This historical pilot remains useful as broad mapping evidence; it is not the
recommended interactive sample. Only aggregate counts were printed, and the
local bundles and reviews remain ignored.

The aggregate CSV evidence pass uniquely matched 57 of the 60 representative
Realm records with no ambiguous fingerprints. It produced consistent evidence
for expense, income, transfer direction, receivable, payable, refund, fee,
discount, and reward types. A local, ignored mapping uses only those evidenced
types. One event-definition-like expense record and two raw type `7` records
remain excluded rather than guessed; fingerprints are never used as source
identity.

The replacement balanced selection uses a requested filler target of 20.
Required structural coverage produces 23 seeds and relationship closure expands
it to 30 source records. It covers all 12 observed raw types, 14 accounts in
four user-facing groups, five units, four transfer pairs, and one recurring
period. The mapped preview emits 32 generic Activity rows across 14 account
files, including five non-zero opening balances. It skips one event definition
and two unresolved type `7` records rather than guessing their meaning.

The approved private representative import first ran against a freshly prepared
web E2E database through Wealthfolio's existing Activity import UI. The broad
pilot persisted 65 Activities and replaying it reported 65 duplicates. The
balanced bundle was then submitted through the same generic check/commit API:
all 32 rows validated, 31 matched stable source identities, and the one missing
row imported. The pilot was reduced through normal application APIs to 14
accounts and 28 human-facing records backed by 32 Activities. Those records
include four composite transfers, eight assigned categories across ten
Activities, and account-group coverage of Cash, Credit, Life / Giftcard, and
Points. Four of the 28 records involve a Points account, avoiding the earlier
reward-transaction bias. Dates are distributed across the latest two local
calendar months for useful transaction-list and calendar testing.

This run also exposed and fixed an inconsistent credit-card rule: the import UI
and core service now both accept `TRANSFER_OUT`, which is required for an
outgoing card transfer or cash advance. An explicit `TransferGroupId` is treated
as internal rather than external, and Spending keeps both linked legs visible
for CASH and CREDIT_CARD accounts. Live reconciliation of the current balanced
sample exposes all 32 Activities as 28 canonical transaction records, including
four two-leg transfer records, with no incomplete-transfer health issue.

The representative custom units are registered as reward units excluded from net
worth. Health checks honor that exclusion, so they do not emit false missing-FX
or generated-valuation issues, while native-unit facts and amounts remain
visible. Follow-up research established conservative current CAD redemption
baselines for six programs with fixed official rules; dynamic airline/hotel
programs remain unvalued. It also established that Moze's six conversion rows
are dated transfer evidence with endpoints opposite Wealthfolio's multiplication
contract, not undated general-purpose valuations. The mapper now reverses those
endpoints and attaches the matching record timestamp. The remaining live health
result is an INFO-level notice for six negative historical cash balances, which
does not indicate a relationship or import-count mismatch.

Realm raw record types cover twelve observed integer values. Some align closely
with CSV type counts, but counts are not identity evidence and are insufficient
for several overloaded cases. Official
[Moze record-field documentation](https://doc.moze.app/introduction) describes
five user-facing types plus system-generated types, but does not document Realm
enum numbers. Realm-to-CSV emission therefore uses only independently evidenced
enum mappings, while unknown types and relationships remain gated on manual
review.

## Acceptance criteria

- [x] All automated importer tests run without the private Moze dataset.
- [x] The representative fixture includes accounts, simple and composite
      records, transfers, refunds, labels, custom units, and schedules.
- [x] Realm extraction and Wealthfolio mapping are separate components joined by
      a versioned neutral bundle.
- [x] Realm source IDs and raw relationship edges survive extraction.
- [x] CSV-only import clearly reports which relationship classes cannot be
      preserved.
- [x] Budget data is skipped in the neutral fixture and does not block other
      data.
- [x] Mapping produces no writes until the user confirms the preview.
- [x] The standalone converter cannot open or write a Wealthfolio database.
- [x] Generated transactions import through Wealthfolio's existing Activity
      import workflow; there is no Moze-specific application importer.
- [x] Invalid explicit allocation sums and unsupported enum meanings are
      reported with actionable reasons. Allocation extraction remains
      deliberately absent where Realm semantics are not yet evidenced.
- [ ] Importing the same source twice creates no duplicate accounts, records,
      Activities, labels, links, or schedule occurrences. Stable Activity
      identity and explicit transfer pairing are covered. The broad-pilot replay
      confirmed all 65 Activity rows as duplicates, and the balanced replay
      matched 31 of 32 rows before adding its one missing case; replay coverage
      for the other entity classes remains pending.
- [x] Economically identical CSV records on distinct source lines remain
      distinct.
- [x] Representative target account effects reconcile exactly in native units.
- [x] Representative transaction, Activity, relationship, label, and schedule
      counts reconcile to documented expectations.
- [x] Spending account opt-in exposes the balanced sample's 32 Activities as 28
      records; all four transfer pairs render as two-leg composites and produce
      no incomplete-transfer warning.
- [x] Reward units excluded from net worth remain reportable in native units and
      do not produce false missing-exchange-rate health issues.
- [x] Commit failure is transactional or recoverable without an unknown partial
      state.
- [ ] Full private dry-run output is local-only and contains aggregate counts,
      warnings, and reconciliation—not raw transaction values in logs.
- [x] The user receives an explicit summary of imported, matched, skipped,
      unsupported, ambiguous, and failed entities before final commit. The
      generated `pre-import-review.json` supplies the decision gate, and the
      local representative reconciliation accounts for every approved outcome.

## Non-goals

- Making Realm a runtime dependency of the Spending domain
- Reproducing every Moze feature
- Migrating budgets
- Treating CSV as relationship-complete
- Uploading source data for cloud conversion
