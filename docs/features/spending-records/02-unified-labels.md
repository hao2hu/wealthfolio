# Step 2: Unified Spending Labels

Status: Core model, transaction UI, filtering, and reporting implemented  
Depends on: [Canonical spending records](./01-canonical-spending-records.md)

## Objective

Replace separate Spending Project, Event, and Tag concepts with one Label
format. A Project is an unbounded label. An Event is a label with optional date
bounds. A Tag is a label without additional behavior.

Categories remain separate because they allocate money and must reconcile.
Schedules remain separate because they generate records.

## Proposed model

```text
spending_labels
- id
- name
- description       optional
- color             optional
- starts_on         optional
- ends_on           optional
- archived_at       optional
- source_system     optional
- source_record_id  optional
- created_at / updated_at

spending_activity_labels
- activity_id
- label_id
- source             manual | import | rule | ai
- confidence         optional
- review_state       proposed | confirmed | rejected
- created_at / updated_at
```

Labels attach to Activities rather than only to parent records. This preserves
line-level context for composite records. A record-level label operation applies
the label to every selected child Activity. Record read models expose the union
of child labels and indicate when a label applies to only part of the record.

## Date semantics

- Dates describe label context; they do not replace Activity timestamps.
- Membership is explicit. An Activity outside the label bounds may still be
  linked, such as an advance flight purchase for a later trip.
- Date bounds enable upcoming/active/completed display, timeline placement, and
  a default report window.
- An unbounded label can still report its observed first/last Activity dates.
- Invalid ranges are rejected; either both bounds or neither may be required by
  the initial UI to avoid unclear half-bounded behavior.

## Reporting semantics

Labels overlap and are not additive partitions. A transaction labeled both
`Travel` and `Sample Trip` contributes to both independent label totals.

Consequently:

- category totals may be summed after allocation reconciliation;
- label totals must not be summed to derive overall spending;
- report responses mark label dimensions as `additive: false`;
- record counts deduplicate SpendingRecords when several child Activities carry
  the same label.

## Existing Event migration

- Each `spending_events` row becomes one label with its name, description,
  color, and date range.
- Each `spending_activity_events` row becomes an Activity-label assignment.
- Event calendar, timeline, detail, and spending summary screens become views
  over labels that have date bounds.
- Event filtering becomes label filtering.
- Event types are not a separate target concept. Their legacy values may be
  retained in migration provenance for audit, but they do not affect behavior.
- Old event APIs remain as temporary compatibility adapters during one migration
  window, then are removed.

## Moze mapping

- Project assignment → label assignment
- Text tag → label assignment
- Bounded project/event → dated label
- Recurring event → schedule, not label
- Multi-record child with its own Project/Tag → label on that child Activity

## AI behavior

- AI sees one `labels[]` field and does not choose among Project/Event/Tag.
- Suggested new labels and assignments require review.
- Dates are proposed only when the user/source supplied meaningful bounds.
- Confirmed manual label assignments are protected from automatic overwrite.
- Rejected assignments can be used as negative examples without storing prompt
  content.

## Implementation outline

- [x] Add label and assignment services/repositories.
- [x] Migrate existing Spending Events and assignments idempotently.
- [x] Replace the transaction-row Event picker with a searchable multi-label
      control that exposes shared and partial composite-record membership.
- [x] Convert event reports into general label reports, with calendar/timeline
      views enabled for dated labels through a compatibility projection.
- [x] Add label filters to record search.
- [x] Add an explicitly non-additive label dimension with distinct parent-record
      counts and conversion coverage.
- [x] Add label assignment source/confidence/review metadata and protect
      confirmed manual assignments from rule/AI overwrite.
- [x] Add desktop/web CRUD and assignment API parity.
- [x] Register labels and assignments as device-sync entities.
- [x] Add one-way compatibility triggers so legacy Event writes remain visible
      as dated labels during the UI migration window.

## Implemented reporting contract

`LabelSpendingSummary` exposes label metadata, optional bounds, observed
Activity dates, converted total, distinct `recordCount`, contributing
`activityCount`, category/day breakdowns, `additive: false`, and structured
conversion coverage. Date-window requests select bounded labels; they do not
silently discard explicitly assigned Activities outside a label's bounds.

The existing calendar/timeline components consume dated label summaries through
a temporary Event-shaped frontend projection. Legacy Event APIs remain available
for the migration window, but they are no longer the reporting source for those
views.

A fresh-database snapshot fixture preserves bounded label metadata, source
identity, and Activity assignment source/confidence/review state. Desktop and
web expose the same core-backed label and assignment CRUD contracts.

## Acceptance criteria

- [x] One persisted Label format represents unbounded, bounded, and ordinary
      labels without a Project/Event/Tag discriminator.
- [x] An Activity can have zero, one, or multiple labels.
- [x] A composite record can expose labels shared by all children and labels
      present on only some children.
- [x] Existing Spending Event names, descriptions, colors, date ranges, and
      Activity assignments migrate without loss.
- [x] Existing event calendar, timeline, detail, filtering, and summary use
      cases are available through labels.
- [x] An Activity outside a label's dates can remain explicitly assigned.
- [x] Label reports identify the dimension as overlapping/non-additive.
- [x] Record counts deduplicate parent records when appropriate.
- [x] Moze Projects and Tags from representative fixtures map to the same label
      schema.
- [x] Re-running migration does not duplicate labels or assignments.
- [x] AI proposals include source, confidence, and review state.
- [x] Confirmed assignments are not replaced by rules or AI.
- [x] Label data and assignments round-trip through snapshot export and device
      sync without losing metadata or creating orphaned assignments.
- [x] Desktop and web expose equivalent core-backed label and assignment CRUD
      contracts.

## Non-goals

- Label groups or enforced “primary project” semantics
- Automatically assigning every Activity inside a label date range
- Summing overlapping label totals into a grand total
- Calendar/reminder behavior unrelated to spending reporting
