# Step 5: Semantic Spending Reporting and AI Contracts

Status: Core query and read tools implemented  
Depends on: Steps 1-4

## Objective

Expose one deterministic spending semantic layer to the UI, AI assistant, CLI,
and future MCP clients. AI should query explicit financial concepts rather than
infer meaning from Activity type strings, notes, or raw database rows.

## Versioned fact model

Define a `spending_facts_v1` read model or equivalent query service. It is
derived from canonical tables and is not a second source of truth.

Representative fields:

```text
record_id
activity_id
occurred_at
posted_at
account_id / account_type
native_amount / native_unit
signed_cash_effect
reporting_amount / reporting_unit
cash_flow_bucket
merchant_id / merchant_name
category_path / allocated_amount
labels[]
schedule_id / occurrence_id
record_relationships[]
status / needs_review
classification_source / confidence
fx_status
```

The view exposes explicit direction. Consumers do not infer signs from Activity
type names.

## Metric semantics

Initial metrics are independently named:

- gross spending
- refunds
- net spending
- income
- saving transfers
- internal transfers
- fees
- transaction count
- Activity/posting count

Every metric defines included Activity types, refund behavior, transfer
behavior, pending/void handling, FX date policy, and record deduplication.

Implemented `spending_facts_v1` definitions:

| Metric              | Definition                                                                                                                       |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `grossSpending`     | Converted absolute amount of Activities explicitly classified as expense or fee. Refunds are not subtracted.                     |
| `refunds`           | Converted absolute amount of Activities explicitly classified as expense refunds.                                                |
| `netSpending`       | `grossSpending - refunds`; it may be negative.                                                                                   |
| `income`            | Converted absolute amount of Activities explicitly classified as income.                                                         |
| `savingTransfers`   | Converted absolute amount of outbound transfers crossing from spending scope into savings/investment scope.                      |
| `internalTransfers` | Posting volume for both legs explicitly classified as internal transfers. It is informational and excluded from spending/income. |
| `fees`              | Expense amount whose normalized cash-flow kind is `fee`; also included in gross spending.                                        |
| `transactionCount`  | Distinct canonical Spending Record IDs; a legacy Activity without a record falls back to its Activity ID.                        |
| `activityCount`     | Distinct economic Activity/posting IDs.                                                                                          |

The default lifecycle scope is `POSTED`. Callers may explicitly request any
combination of `POSTED`, `PENDING`, `DRAFT`, and `VOID`. FX uses each Activity's
date in the requested IANA timezone and the nearest available rate. Missing
conversion excludes the amount, never substitutes zero, while keeping the
record/Activity count and reporting the native excluded total.

## Dimension semantics

Supported initial dimensions:

- day, week, month, year
- account and account type
- merchant
- category and subcategory
- label
- schedule
- native unit
- status/review state

Categories are allocated/additive. Labels are overlapping/non-additive. Query
responses state this distinction so humans and AI do not sum overlapping label
totals.

## Query contract

A typed request should support:

```json
{
  "period": {
    "from": "2026-01-01",
    "to": "2026-12-31",
    "dateBasis": "occurred"
  },
  "filters": {
    "accountIds": [],
    "categoryIds": [],
    "labelIds": [],
    "merchantIds": [],
    "scheduleIds": [],
    "statuses": []
  },
  "metrics": ["netSpending", "transactionCount"],
  "groupBy": ["month", "label"],
  "reportingUnit": "CAD"
}
```

The service validates supported combinations and applies server-side
aggregation. AI does not receive arbitrary SQL access.

The first implementation supports zero or one `groupBy` dimension per request.
Multi-dimensional pivots remain a deliberate follow-up so the first contract
stays easy to reconcile and bound.

## Coverage and lineage

Every result includes:

- applied period, timezone, filters, and date basis;
- reporting unit and FX as-of policy;
- included/excluded record and Activity counts;
- missing conversions and native excluded totals;
- uncategorized and unreviewed counts;
- metric/dimension semantic version;
- data-as-of timestamp;
- drill-down record IDs or a stable follow-up cursor where appropriate.

## AI tool surface

Initial tools should separate reads from proposals:

- search spending records
- query/aggregate spending
- inspect one record and its relationships
- list upcoming schedules
- draft record/label/category corrections
- draft schedule creation or change

All mutation tools follow draft → review → commit. Tool output uses stable IDs,
Decimal strings where precision matters, compact defaults, and bounded result
sizes.

## Provenance

Normalized values remain typed columns. A small provenance sidecar records the
origin of inferred or normalized fields:

```text
activity_or_record_id
field_name
source             manual | provider | import | rule | ai
confidence
review_state
source_rule_or_model_id
updated_at
```

Prompt contents and hidden reasoning are not persisted as provenance.

## Implementation outline

- Write metric and dimension contracts before query code.
- Implement one shared service used by frontend, server, and agent tools.
- Replace event-specific reports with label-driven queries.
- Add coverage/lineage envelopes and drill-down.
- Expand agent-tool DTOs and schemas.
- Add deterministic snapshots and live evaluations using representative data.
- Keep UI calculations presentation-only; financial aggregation remains in the
  backend service.

## Implemented surface

- Shared Rust service: `SemanticSpendingService`.
- Desktop command and web endpoint: `query_semantic_spending` and
  `POST /api/v1/spending/semantic-query`.
- Typed frontend adapter; UI features can consume the same response without
  reimplementing financial math.
- AI/MCP read tools: `query_spending` and `list_upcoming_spending_schedules`.
- Draft-only AI schedule tool: `draft_spending_schedule`. Its output is reviewed
  in a dedicated card and only the user's confirmation calls the existing
  schedule creation adapter; no agent-callable schedule commit tool exists.
- Tool monetary values are decimal strings with explicit reporting/native units.
  Service/API values retain the repository's normal Decimal transport.
- Read tools use `activities:read`, accept typed filters only, and do not expose
  SQL or mutate schedules/records.
- Contract snapshots pin all three new tool schemas. A representative draft
  output snapshot preserves an exact decimal amount and explicit unit, and
  semantic output tests pin version, transaction/Activity counts, non-additive
  label metadata, and missing-conversion totals. Catalog tests deny calls with
  missing scopes and exclude schedule commit tools from the assistant.
- The schedule review-card test proves that no write occurs before confirmation,
  incomplete account resolution disables confirmation, and the confirmed path
  calls the existing schedule adapter.
- Semantic spending and upcoming-schedule read tools have dedicated compact and
  full cards. Compact mode discloses no monetary values; full mode preserves
  transaction/Activity and FX-coverage semantics, and both full cards use the
  existing balance-privacy setting. Frontend tests cover compact rendering,
  privacy, coverage warnings, and recurring amount display.
- Live web verification used a representative two-posting composite. The shared
  endpoint returned gross spending `12`, fees `2`, transaction count `1`,
  Activity count `2`, one drill-down record ID, and complete CAD coverage.

## Acceptance criteria

- [x] Metric semantics are documented and versioned.
- [x] UI and AI receive equal totals for identical requests.
- [x] `transactionCount` and `activityCount` are both available and demonstrably
      different for composite fixtures.
- [x] Transfers, refunds, composite records, allocations, pending/void states,
      and custom units produce their documented metrics.
- [x] Category groups reconcile to the applicable monetary total.
- [x] Label groups are marked non-additive and overlapping assignments do not
      inflate the overall total.
- [x] Every converted result includes FX coverage and missing-conversion detail.
- [x] Drill-down records reconcile to aggregate totals for additive dimensions.
- [x] AI can answer representative merchant/category/label/schedule questions
      without parsing notes or calculating across raw pages.
- [x] AI tools cannot issue arbitrary SQL or bypass portfolio scope.
- [x] AI mutations produce reviewable drafts and preserve confirmed values.
- [x] Tool schemas, outputs, permissions, compact display behavior, and safety
      boundaries have snapshot/evaluation coverage.
- [x] Representative Tier B report performance is accepted for the current scope
      on desktop and web; no hard latency threshold is required yet.

## Non-goals

- Natural-language-to-SQL
- Persisting model chain-of-thought
- Financial advice or autonomous money movement
- Hiding data-quality gaps to produce a complete-looking answer
