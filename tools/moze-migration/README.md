# Moze migration converter

Standalone, local-only converter. It reads a Moze CSV export and emits one
generic Wealthfolio Activity-import CSV per source account plus a reconciliation
manifest. It has no SQLite dependency and cannot write a Wealthfolio database.

Representative mode is the default:

```sh
cargo run --manifest-path tools/moze-migration/Cargo.toml -- \
  --input /path/to/moze.csv \
  --output tools/moze-migration/output/pilot
```

This selects up to 48 rows while retaining at least one example of every source
type and unit encountered early enough to fit. Use `--limit N` to adjust it.
Only use `--all` after the representative manifest and CSV previews reconcile.

Moze CSV opening-balance rows have no date. Non-zero rows are skipped unless an
explicit `--opening-date YYYY-MM-DD` policy is supplied; zero rows are always
omitted. The confirmed timestamp policy treats dates before 2021-08-18 as UTC+8
(`Asia/Taipei`) and dates on or after 2021-08-18 as Vancouver local time
(`America/Vancouver`) before converting them to RFC3339 UTC. The defaults can be
reviewed or overridden with `--historical-timezone`, `--timezone-cutover`, and
`--timezone`.

Import the generated files through Wealthfolio's existing account Activity CSV
workflow. The manifest lists the account correspondence and fields to confirm.
CSV cannot preserve Realm relationships, schedules, composites, or stable Realm
IDs; those remain explicit warnings and require the later Realm neutral-bundle
extractor.

After creating or matching the destination accounts, enable Spending and add the
complete reviewed `CASH`/`CREDIT_CARD` account set through Wealthfolio's
existing Spending settings screen or `PUT /api/v1/spending/settings`. Without
that opt-in, Activities exist in the ledger but are intentionally absent from
the Spending transaction view and reports.

## Realm neutral bundle

The separate macOS Realm extractor emits a source-oriented version 1 bundle.
Validate that bundle with this portable Rust tool before writing any mapping:

```sh
cargo run --manifest-path tools/moze-migration/Cargo.toml -- \
  --neutral-input tools/moze-migration/output/realm-pilot.json \
  --evidence-csv /path/to/moze.csv \
  --output tools/moze-migration/output/realm-review
```

This creates `neutral-review.json`. Validation checks source-ID uniqueness,
required account/unit/entity references, transfer endpoints, confirmed record
edges, exact monetary/rate strings, and any explicit category-allocation groups.
Allocation groups must reference known records/categories, contain non-negative
amounts, and reconcile exactly to their source-provided expected total. The
Realm extractor must omit this optional evidence until its source semantics are
understood; the validator never derives allocations from similarly valued
records or relationship field names. Unknown raw identifiers remain warnings
rather than guessed relationships. A structurally valid bundle is
`readyForMapping`; it is deliberately never `readyForImport` until raw enums and
relationships have evidence-backed mappings and generated CSV is reviewed
through Wealthfolio's existing importer.

`--evidence-csv` is optional. It compares the neutral sample with the CSV using
unique exact fingerprints that exclude source type and IDs, and adds only
aggregate raw-type-to-CSV-type counts to the review. No account, merchant, note,
amount, date, or source ID is copied into the review. Fingerprint agreement is
mapping evidence, not source identity; it cannot by itself authorize attaching a
Realm ID to a CSV row.

After a mapping has been established from reviewed evidence, pass it explicitly:

```sh
cargo run --manifest-path tools/moze-migration/Cargo.toml -- \
  --neutral-input tools/moze-migration/fixtures/representative-realm-neutral-v1.json \
  --mapping tools/moze-migration/fixtures/representative-realm-mapping-v1.json \
  --output tools/moze-migration/output/synthetic-mapping
```

The committed mapping is synthetic-only. It demonstrates the contract without
asserting that private Realm enum values are understood. Mapping is refused when
structural validation fails. Successful mapping emits account CSV files and
`mapping-manifest.json`; import them through Wealthfolio's existing Activity
preview. It also emits `follow-up-plan.json` for custom-unit, valuation, unified
label, category-assignment, and recurring-schedule candidates. Reviewed
`categoryMappings` map Moze classification IDs to existing Wealthfolio
`spending_categories` IDs. Assignments resolve imported Activities by stable
source identity and use the existing bulk-assignment API after the CSV commit;
unmapped classifications remain uncategorized instead of being guessed.
`SourceSystem`, `SourceRecordId`, and `TransferGroupId` preserve stable source
identity and explicit transfer pairing through that generic workflow. Each CSV
intentionally omits an `Account` column because the existing workflow already
requires selecting its destination account; the manifest is the authoritative
source-account-to-file correspondence.

Realm account `originalAmount` is preserved independently of undocumented
record-type enums. Each non-zero value becomes an account-scoped Activity dated
at the Realm account creation timestamp, with subtype `OPENING_BALANCE`, an
explicit review note, and stable source ID `opening-balance:<account-id>`. Asset
and credit-account signs determine whether it is a deposit or withdrawal. Zero
balances produce no Activity. `openingBalanceRowCount` in the mapping manifest
makes this treatment auditable.

`pre-import-review.json` is the aggregate decision sheet. It reports counts and
required confirmations for emitted, skipped, unresolved, and failed entities,
contains no transaction amounts, and remains local with the other generated
output. Its `entitySummary` names imported, matched, planned, skipped,
unsupported, ambiguous, and failed counts explicitly. Before preview, `imported`
and `matched` are necessarily zero and `matchedPendingExistingPreview` remains
true; the converter never claims target state it cannot observe.

The mapping run also emits `reconciliation-input-template.json`. After each
account CSV has gone through Wealthfolio's existing preview/commit, copy its
aggregate import result and import-run ID into the corresponding entry. Record
created, matched, skipped, and failed counts for each reviewed follow-up group;
do not add transaction values or descriptions. Validate the filled copy with:

```sh
cargo run --manifest-path tools/moze-migration/Cargo.toml -- \
  --reconciliation-input /path/to/filled-reconciliation.json \
  --output tools/moze-migration/output/final-reconciliation
```

This writes `reconciliation-report.json`. It rejects count mismatches,
duplicates exceeding skips, missing outcomes, and a failed transactional import
that claims inserted rows. `readyForFinalCommit` is true only when every source
file and follow-up group is accounted for and the failed count is zero. The
report contains IDs, filenames, import-run IDs, and aggregate counts only; the
tool still never reads Wealthfolio's database.

### Apply structured record metadata

The generic Activity CSV preserves Moze `name`, `store`, and `description` in
the immutable imported comment, but it cannot populate SpendingRecord fields.
After the reviewed CSV files have been committed, resolve their stable source
identities and preview the structured follow-up through the running Wealthfolio
API:

```sh
cargo run --manifest-path tools/moze-migration/Cargo.toml -- \
  --neutral-input /path/to/realm-representative.json \
  --mapping /path/to/reviewed-mapping.json \
  --apply-record-metadata \
  --base-url http://127.0.0.1:8088/api/v1 \
  --output /path/to/metadata-dry-run
```

The aggregate report lists resolved, proposed, ambiguous, and failed counts
without transaction text or amounts. Add `--commit` only after reviewing the dry
run. Commit maps Moze `store` to a reusable canonical merchant, `name` to the
transaction title, and `description` to the memo through existing Spending
endpoints. It never overwrites a non-empty title, memo, or merchant, and a
replay therefore proposes no changes. The original imported description remains
unchanged for provenance.

The approved private representative run imported 65 Activities from 23 account
files into a fresh Wealthfolio database. A complete replay classified all 65
rows as duplicates without increasing the persisted count. Its ignored,
aggregate-only reconciliation also accounts for 23 accounts, 12 units, five
labels, 45 label assignments, six skipped undated valuations, one skipped
uncertain record link, and 19 skipped ambiguous relationships, with zero
failures. This validates the bounded representative workflow; it does not claim
that a later full-export run will be lossless.

Project and direct record-tag relationships become target-shaped label plans.
Assignments still resolve Activities by stable source identity after the CSV
commit; they never use economic fingerprints. Recurring definitions retain raw
period evidence and stay `needsReview` until enum, timezone, account, and
historical-occurrence policies are confirmed. The plan names the existing web
API contracts but performs no API calls itself.

Referenced Moze currencies preserve their code, name, symbol, base code, market,
raw decimal fields, and default/online flags as review candidates. Conversion
rates remain exact decimal strings. Moze's stored multiplier expresses how many
base units one target unit buys, so the follow-up plan reverses the source
endpoints for Wealthfolio's `from * rate = to` contract. When the conversion is
attached to an included record, that record's `occurredAt` becomes the proposed
effective timestamp; otherwise the timestamp remains review-required. The tool
does not infer whether an unfamiliar unit is a custom currency or reward,
interpret Moze's decimal enums, or invent a missing valuation timestamp. After
review, units and valuations use the existing `/api/v1/spending/units` and
`/api/v1/spending/unit-valuations` contracts; the tool never writes them
directly.

Included `refundID` record edges become typed `refund_of` candidates, but stay
review-required until their direction and both canonical SpendingRecord IDs are
confirmed. Unknown target kinds, out-of-selection record targets, and unmapped
relationship fields remain explicit unresolved assignments. Transfer entities
continue through the CSV `TransferGroupId` path and are not duplicated as record
links.
