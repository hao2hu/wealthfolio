# Step 7: Spending Engine and Workspace Reimagination

Status: Approved for implementation  
Depends on: Steps 0-6  
Branch: `spending-reimagination`

## Objective

Make Spending a first-class Wealthfolio domain and workspace without duplicating
the account, unit, FX, sync, or AI infrastructure already provided by the host.
The Spending engine owns human transaction semantics. Core `Activity` remains an
accounting projection used by balances, net worth, and investment calculations.

This step replaces the current experience of embedding Spending inside the
investment-oriented Activities page with a purpose-built workspace containing:

- Overview
- Transactions
- Accounts
- Calendar
- Insights

Budget targets and rollovers are not part of this workspace.

## Architectural decision

```text
External import / manual entry / schedule / AI draft
                         |
                         v
                  SpendingRecord
       merchant, title, memo, category allocations,
       labels, recurrence origin, relationships, review state
                         |
                  1..n memberships
                         v
                      Activity
       account, native unit, amount, fee, cash-flow effect
                         |
              balances / net worth / portfolio
```

### Ownership rules

`SpendingRecord` owns:

- canonical merchant;
- user-facing transaction name;
- original source description;
- memo;
- occurrence time;
- review state and metadata provenance;
- composition and child roles;
- record-to-record relationships;
- labels and schedule occurrence context.

`Activity` owns:

- destination account;
- canonical accounting type and subtype;
- native amount, fee, currency, and FX inputs;
- provider/import identity needed for accounting idempotency;
- balance and portfolio effects.

Categories and splits allocate the monetary effect of an Activity. They remain
separate from labels because category totals are additive and labels overlap.

The Spending UI must not parse `Activity.notes` to reconstruct merchant, name,
memo, relationships, or recurrence. Legacy notes may appear only as an explicit
raw-description fallback with reduced presentation priority.

## Workspace information architecture

The canonical route is `/spending`. It owns a shared header, period context,
account scope, reporting unit, and primary actions.

| View         | Route                    | Primary question                                     |
| ------------ | ------------------------ | ---------------------------------------------------- |
| Overview     | `/spending`              | What is happening with my spending now?              |
| Transactions | `/spending/transactions` | What did I spend, receive, transfer, or adjust?      |
| Accounts     | `/spending/accounts`     | Which cash and credit accounts drive this picture?   |
| Calendar     | `/spending/calendar`     | What happened and what recurring items are upcoming? |
| Insights     | `/spending/insights`     | Where, when, and why did spending change?            |

Existing `/activities?tab=spending` links remain supported during rollout and
redirect to `/spending/transactions` while preserving compatible filters.
Settings continue to own configuration: category taxonomy, rules, units, account
opt-in, and advanced schedule management. Everyday schedule review belongs in
Calendar.

## Shared workspace behavior

- Desktop uses a compact horizontal sub-navigation below the page header.
- Mobile uses the same destinations in a horizontally scrollable tab bar.
- Period, account, and reporting-unit selections are URL-addressable where
  practical and persist only after explicit user interaction.
- Every view names transaction counts and Activity counts separately.
- Currency coverage is visible whenever totals exclude native-unit Activities.
- Empty, loading, error, and needs-review states are view-specific.
- Keyboard navigation, focus visibility, semantic headings, and screen-reader
  labels are required in every slice.

## Target read contracts

### SpendingRecordSummary

The transaction list consumes a record-first DTO instead of a flattened Activity
with an optional record sidecar.

```text
SpendingRecordSummary
- id
- occurredAt
- merchant { id, canonicalName } | null
- title | null
- originalDescription | null
- memo | null
- reviewState
- source { system, scope, recordId } | null
- activities[]
  - id, role, accountId, activityType, subtype
  - nativeAmount, currency, fee
  - cashFlowBucket, cashFlowKind
- accounts[] { id, name, type, currency }
- categorySummary | splitSummary | null
- labels[]
- scheduleOccurrence | null
- relationshipSummary[]
- nativeTotals[]
- reportingTotal | unavailable-with-coverage-reason
```

The DTO is assembled by the Spending engine. Frontend code must not infer record
composition from row ordering or duplicate record IDs.

### SpendingAccountSummary

```text
SpendingAccountSummary
- account identity and type
- native currency and current balance
- includedInSpending
- period spending, income, refunds, and fees
- transactionCount and activityCount
- uncategorizedCount and needsReviewCount
- latestTransactionAt
- conversionCoverage
```

The account remains owned by Wealthfolio core. This is a Spending projection,
not a second account entity.

### SpendingCalendarDay

```text
SpendingCalendarDay
- localDate
- postedRecords[]
- scheduledOccurrences[]
- activeBoundedLabels[]
- nativeTotals[]
- reportingTotal and coverage
```

Calendar combines facts and expectations without treating a schedule as a posted
transaction. Posted records affect balances; future occurrences do not.

## Import boundary

Generic Activity CSV remains available for investment and simple cash imports.
Structured Spending migrations use a versioned, reviewable bundle:

```text
SpendingImportBundle v1
- accounts to match or create
- units and valuations
- records with structured merchant/title/description/memo
- child Activity postings
- category assignments and splits
- labels and assignments
- schedules and occurrence policy
- typed record relationships
- reconciliation expectations
```

The external Moze tool creates the bundle and never writes SQLite. Wealthfolio
previews and commits it through the same desktop/web service contract. Commit is
transactional per reviewed batch, source-identity idempotent, and returns
created, matched, skipped, ambiguous, and failed counts.

The current CSV-plus-follow-up workflow remains a compatibility path until the
structured bundle passes representative replay and reconciliation.

## Delivery phases

### Phase 0 — Baseline and guardrails

Scope:

- validate the existing Steps 0-6 implementation on the new branch;
- commit the current engine as a traceable baseline;
- pin representative record, transfer, unit, label, schedule, and semantic
  contracts;
- document known gaps without expanding scope.

Acceptance criteria:

- [ ] Rust format, check, focused tests, frontend type-check, lint, and relevant
      E2E tests pass;
- [ ] desktop and web contracts agree for every existing Spending entity;
- [ ] the preview server starts against a clean representative database;
- [ ] no private Moze data becomes tracked;
- [ ] baseline commit contains no unrelated refactor.

### Phase 1 — Record-first application boundary

Scope:

- add `SpendingRecordSummary` query and repository projections;
- include canonical merchant data rather than only `merchantId`;
- add update commands for title, memo, merchant, occurrence time, and review
  state with explicit metadata source;
- preserve immutable original description and source identity;
- expose equivalent Axum and Tauri contracts;
- update semantic reporting to consume record identity directly.

Acceptance criteria:

- [ ] one query returns all fields required for a transaction row;
- [ ] merchant, title, original description, and memo remain distinct;
- [ ] a composite record returns all child Activities and roles exactly once;
- [ ] missing FX produces an unavailable reporting total with coverage detail;
- [ ] edits cannot alter Activity accounting fields accidentally;
- [ ] source description and source identity survive edits and sync;
- [ ] desktop/web serialization tests pass from the same fixture.

### Phase 2 — Spending workspace shell

Scope:

- introduce `/spending` layout and navigation;
- add Overview, Transactions, Accounts, Calendar, and Insights route slots;
- move current Spending dashboard and Insights under the workspace;
- redirect the legacy Activities Spending tab;
- retain deep links and compatible filters.

Acceptance criteria:

- [ ] every workspace view is directly addressable and refresh-safe;
- [ ] desktop and mobile navigation expose the same destinations;
- [ ] legacy Spending URLs preserve date/account/search filters when redirected;
- [ ] investment Activities behavior is unchanged;
- [ ] page headings and navigation are accessible.

### Phase 3 — Redesigned Transactions

Scope:

- render one row/card per `SpendingRecordSummary`;
- use separate Merchant, Name, and Notes fields;
- show account, category/split, labels, amount, unit, review state, and
  composition;
- provide a record detail drawer for child postings and relationships;
- edit record metadata independently from accounting postings;
- keep batch category/label/review operations record-aware.

Desktop table:

```text
Date | Merchant | Name | Account | Category | Labels | Amount | Status | ...
```

Notes appear in an optional detail/expanded row rather than being concatenated
into the Name cell. On mobile, merchant/name/notes retain visual separation in
one card.

Acceptance criteria:

- [ ] structured fields never display as one concatenated string;
- [ ] legacy records clearly label raw description fallback;
- [ ] transfers display as one transaction with both accounts;
- [ ] mixed-unit composite records show native components and coverage;
- [ ] category and label edits invalidate all affected workspace queries;
- [ ] list virtualization or pagination remains responsive at 10,000 records;
- [ ] keyboard and mobile actions cover every desktop row action.

### Phase 4 — Spending Accounts

Scope:

- show opted-in cash and credit-card accounts as Spending summaries;
- distinguish asset balance from credit balance and available reporting totals;
- surface uncategorized, review, missing-FX, and incomplete-transfer counts;
- open Transactions with the selected account filter;
- link to core account editing rather than duplicating ownership.

Acceptance criteria:

- [ ] account type comes from core and is never inferred from its name;
- [ ] credit cards use credit-card cash-flow semantics;
- [ ] all totals state native/reporting units and conversion coverage;
- [ ] disabling an account removes it from Spending without deleting Activities;
- [ ] account cards reconcile to the same semantic query used by Insights.

### Phase 5 — Calendar and recurrence

Scope:

- add month calendar with posted records and upcoming schedule occurrences;
- distinguish posted, expected, skipped, and failed occurrences visually;
- show bounded labels as contextual overlays, not transaction categories;
- support occurrence review, skip, and generation through existing schedule
  contracts;
- provide agenda view for small screens.

Acceptance criteria:

- [ ] timezone boundaries match the configured application timezone;
- [ ] future occurrences never affect balances or actual spending;
- [ ] generated occurrences link to exactly one canonical record;
- [ ] skipped occurrences remain auditable;
- [ ] calendar day totals expose missing conversion coverage;
- [ ] DST, month-end, leap-day, and Vancouver/Taipei migration cases pass.

### Phase 6 — Overview and Insights consolidation

Scope:

- rebuild Overview from semantic Spending queries;
- show spending, income, refunds, fees, account coverage, review queue, upcoming
  recurring items, and recent records;
- remove budget-dependent language and widgets;
- retain deeper category, merchant, account, label, and time analysis in
  Insights;
- make every chart drill into the filtered Transactions view.

Acceptance criteria:

- [ ] all headline totals reconcile to the semantic query response;
- [ ] charts use explicit metrics and dimensions rather than local inference;
- [ ] every chart or summary has a transaction drill-through;
- [ ] missing FX and uncategorized coverage are visible;
- [ ] Overview remains useful with no schedules, labels, or merchant cleanup.

### Phase 7 — Structured migration and AI

Scope:

- implement `SpendingImportBundle v1` preview and commit;
- update the Moze tool to emit the bundle from representative Realm data;
- import merchants, names, raw descriptions, categories, labels, relationships,
  units, valuations, and reviewed schedules without note parsing;
- expose record-first read tools and reviewable edit drafts to AI;
- publish a stable read-only summary contract suitable for a future add-on.

Acceptance criteria:

- [ ] representative import and replay reconcile without duplicate records;
- [ ] account type, timezone cutover, opening balances, and FX policy remain
      correct;
- [ ] merchant/name/memo fields are queryable independently after import;
- [ ] no migration code opens the Wealthfolio database directly;
- [ ] AI answers cite semantic version, period, timezone, reporting unit, and
      coverage;
- [ ] AI writes require explicit review and commit.

## Testing strategy

- Rust unit tests for invariants, projections, scheduling, and semantic totals.
- SQLite repository tests for joins, lifecycle, sync outbox, and idempotency.
- Shared transport fixtures for Tauri and Axum parity.
- Vitest component and view-model tests for fallback and responsive behavior.
- Playwright E2E tests using the repository's mandatory fresh-database harness.
- Visual verification at desktop, compact table, and mobile widths.
- Representative migration tests only; private full-data reconciliation remains
  local and ignored.

## Performance budgets

- Transaction first page: at most two backend round trips.
- Default page size: 50 records; API pagination is record-based.
- No N+1 merchant, category, label, membership, or account lookup.
- Calendar loads one visible month plus bounded leading/trailing days.
- Account summaries execute as one grouped query, not one query per account.
- Semantic responses include `dataAsOf` and conversion coverage for caching.

## Commit strategy

The branch history should remain reviewable:

1. `docs(spending): plan record-first workspace reimagination`
2. `feat(spending): expose record-first transaction summaries`
3. `feat(spending): add dedicated workspace navigation`
4. `feat(spending): redesign transaction list around records`
5. `feat(spending): add account summaries`
6. `feat(spending): add calendar and recurring agenda`
7. `feat(spending): add structured import bundle`

Tests may be committed with the feature they verify. Mechanical formatting must
not be mixed with unrelated behavior changes. The branch remains local until the
user explicitly authorizes a push.

## Extraction checkpoint

After Phases 1-6, reconsider a standalone product only if at least one of these
is true:

- Spending requires an independent release or identity;
- bank ingestion or collaboration cannot fit Wealthfolio's local-first runtime;
- the shared account/unit/FX contracts cause continuing cross-domain coupling;
- a stable external API and add-on dashboard slot exist and can replace direct
  in-process integration.

If extraction is justified, `crates/spending`, its storage adapter, and the
versioned API become the extraction seam. No UI phase should depend directly on
SQLite details.
