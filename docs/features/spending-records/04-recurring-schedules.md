# Step 4: Recurring Spending Schedules

Status: Core scheduling, generation, sync, and management UI implemented  
Depends on: [Canonical spending records](./01-canonical-spending-records.md),
[Unified labels](./02-unified-labels.md), [Units and FX](./03-units-and-fx.md)

## Objective

Provide deterministic recurring transaction generation as a first-class Spending
capability. Schedules are separate from labels: a label describes context, while
a schedule creates future SpendingRecords.

## Proposed model

```text
spending_schedules
- id
- name
- timezone
- frequency             daily | weekly | monthly | yearly
- interval
- start_date
- end_date              optional
- next_occurrence
- status                active | paused | ended
- template_version
- template_payload
- predecessor_id        optional
- source_system         optional
- source_record_id      optional
- created_at / updated_at

spending_schedule_occurrences
- id
- schedule_id
- scheduled_for
- spending_record_id    optional until generated
- status                upcoming | generated | skipped | overridden
- template_version
- created_at / updated_at
```

`template_payload` is a versioned SpendingRecord draft containing child Activity
specifications, category allocations, and label assignments. It is validated by
the same domain services as manual record creation.

## Generation semantics

- `(schedule_id, scheduled_for)` is unique.
- Generation is deterministic and idempotent.
- Opening the application or Spending module generates a bounded upcoming
  horizon; a permanent background daemon is not required.
- Posted balance effects occur only when generated Activities have the
  appropriate lifecycle status.
- Timezone and local calendar rules determine schedule dates.
- Month-end behavior is explicit and tested for short months and leap years.

## Editing lifecycle

- **Edit this occurrence:** create/update one override without modifying the
  schedule template.
- **Skip this occurrence:** retain an auditable skipped occurrence.
- **Edit this and future:** end the current schedule immediately before the
  selected occurrence and create a successor schedule.
- **Stop recurring:** end future generation while preserving prior records.
- **Pause/resume:** move `next_occurrence` deterministically without duplicating
  generated records.

## Import semantics

- Imported schedule definitions retain source identity.
- Existing generated records link to matching occurrences when the source
  relationship is reliable.
- An imported future occurrence is not generated again.
- Ambiguous or unsupported recurrence rules remain reviewable and do not
  silently degrade to one-time records.
- Installments may use the schedule foundation later but are not required by
  this step.

## AI behavior

- AI may identify a likely recurrence and draft a schedule proposal.
- AI may answer questions about upcoming or changed recurring spending through
  read-only schedule tools.
- Creating, changing, skipping, or ending a schedule requires user confirmation.
- Similar historical transactions alone are insufficient authorization to create
  a schedule.

## Implementation outline

- [x] Add schedule/occurrence models, validation, repositories, and sync
      entities.
- [x] Implement a pure recurrence calculator with deterministic clock/timezone
      inputs.
- [x] Implement idempotent occurrence generation through Activity and
      SpendingRecord services. Generated Activities start as `PENDING`.
- [x] Add schedule list/editor plus generate, skip, pause/resume, and stop
      controls.
- [x] Add existing-record linking, explicit override status, source identity,
      and review reasons for imported definitions.
- [x] Add draft/read AI tool contracts and focused contract tests.

## Implemented behavior

- The calculator derives every date from the original anchor, preventing a
  January 31 schedule from drifting after February. Leap-year and Vancouver DST
  cases have focused tests.
- Materialization uses deterministic occurrence IDs and the database enforces
  `(schedule_id, scheduled_for)` uniqueness. A live double-run produced no
  duplicates.
- Generating an occurrence creates stable source/idempotency keys, child
  Activities, a canonical SpendingRecord, template categories, and confirmed
  template labels. Repeating the operation returns the same generated
  occurrence.
- Generated Activities are pending. The live representative run confirmed the
  pending lifecycle, grouped record identity, local-noon timestamp conversion,
  and inherited label assignment.
- A fresh-database web E2E now covers a two-Activity recurring composite. It
  verifies exact CAD amounts, payment/fee roles, category assignments, bounded
  label inheritance, schedule/occurrence source identity, one transaction vs two
  Activities, and idempotent repeat generation through the real API stack.
- The same E2E edits one generated pending Activity and verifies the schedule
  template and next sibling occurrence remain unchanged; an idempotent
  generation retry also preserves the one-off edit.
- Schedule-template amounts serialize as exact decimal strings while accepting
  string or numeric input, matching the frontend and AI contracts without a
  floating-point JSON boundary.
- Incremental device-sync replay has a typed schedule/occurrence fixture that
  preserves timezone, recurrence, template payload, source identity, and review
  state with parent-before-child table ordering.
- Snapshot export and restore has a fresh-database round-trip fixture that
  preserves the exact schedule template, source identity, review state,
  occurrence linkage, status, and sync cursor.
- A linked existing record can be marked generated or overridden, allowing an
  importer to attach reliable historical matches without regenerating them.
- “This and future” is represented by ending the predecessor immediately before
  the effective date and creating a source-linked successor. The core/API path
  exists; the dedicated edit dialog remains to be added.
- `list_upcoming_spending_schedules` is read-only. `draft_spending_schedule`
  returns an exact-decimal, account-resolved draft but has no persistence path
  of its own. The in-app review card creates through the existing schedule
  adapter only after the user clicks **Confirm and create**; the assistant and
  MCP catalogs expose no schedule commit tool.

## Acceptance criteria

- [x] Daily, weekly, monthly, yearly, and interval-based representative
      schedules generate expected dates.
- [x] Month-end, leap-year, daylight-saving, and timezone scenarios are
      deterministic.
- [x] Re-running generation creates no duplicate occurrences or records.
- [x] Generated records contain the expected child Activities, allocations,
      labels, units, and source identity.
- [x] Editing one occurrence leaves the schedule and sibling occurrences
      unchanged.
- [x] “Edit this and future” creates a successor without overlapping generation
      through the core/API contract.
- [x] Skipping and terminating preserve historical generated records.
- [x] Imported generated records can be linked rather than regenerated.
- [x] Unsupported imported rules are surfaced for review with a reason.
- [x] Schedule creation through AI is confirmation-gated; schedule mutation
      tools are not exposed.
- [x] Schedule and occurrence data round-trip through snapshot export and device
      sync.
- [x] Desktop and web expose equivalent core-backed schedule/occurrence
      contracts, with the representative web path covered by fresh-database E2E.
- [x] No schedule affects account balances without a generated Activity, and
      generated Activities remain pending until explicitly posted.

## Non-goals

- Budget recurrence
- General-purpose reminders or calendar management
- Automatic bill payment
- Full installment/loan amortization in the first release
