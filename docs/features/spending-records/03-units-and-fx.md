# Step 3: Units, Custom Currencies, and FX Coverage

Status: Registry and reporting-coverage foundation implemented  
Depends on: [Representative fixtures](./00-representative-fixtures.md),
[Canonical spending records](./01-canonical-spending-records.md)

## Objective

Support ISO fiat currencies, user-defined currencies, and reward/point units
without weakening reporting correctness. Replace the assumption that every
Activity currency is a three-letter fiat code with registry-backed unit
semantics.

## Proposed model

```text
units
- code                  stable key used by Activity.currency
- name
- symbol
- kind                  fiat | custom_currency | reward
- decimal_places
- valuation_unit_code   optional
- include_in_net_worth
- archived_at           optional
- created_at / updated_at

unit_valuations
- from_unit_code
- to_unit_code
- rate
- effective_at
- source                market | manual | import
- source_record_id      optional
```

The first implementation may retain `Activity.currency` as the persisted unit
key to minimize core churn. Validation resolves that key through the unit
registry instead of relying on string length.

## Valuation semantics

- Native amounts are always retained and reportable.
- Fiat market FX continues through the existing FX service.
- Custom and reward units require an explicit imported or manual valuation path
  before they contribute to a converted total.
- Rates are effective-dated and preserve source provenance.
- A report never substitutes zero for an unconverted non-zero amount.
- Every converted report includes coverage and excluded native totals.

Example coverage envelope:

```json
{
  "reportingUnit": "CAD",
  "includedRecordCount": 18,
  "excludedRecordCount": 2,
  "missingConversions": ["POINT"],
  "coverageRatio": 0.9
}
```

## Precision

- Persist monetary values with Decimal semantics, never binary floating point.
- Each unit defines display precision independently from calculation precision.
- Import preserves original precision where available.
- Rounding occurs only at explicit display or settlement boundaries.

## Compatibility

- Seed known fiat currencies lazily or from the existing currency catalog.
- Existing three-letter Activity currencies continue to resolve unchanged.
- Existing FX pairs and aliases remain valid.
- Unknown historical codes are registered as review-required custom units rather
  than rejected or silently rewritten.

## Implementation outline

- [x] Add registry models, repository, and service validation.
- Route account and Activity unit validation through the registry.
- [x] Allow the existing FX graph to accept registered non-three-letter unit
      codes and publish effective-dated custom valuations into the existing FX
      quote path.
- Update formatting to use unit symbol and decimal-place metadata.
- [x] Add structured conversion coverage to period and label summaries; extend
      the remaining breakdown projections before marking this step complete.
- [x] Add unit management and manual valuation UI.
- [x] Add desktop/web unit and valuation API parity plus device sync.
- [x] Add generic export/import support.

## Implemented foundation

- Migration `2026-08-29-000005_units_and_valuations` backfills existing
  Activity/account codes, flags unfamiliar historical codes for review, and
  stores Decimal rates as text with provenance.
- The registry accepts representative codes such as `GC`, `POINT`, and
  `STORE_CREDIT`; service validation rejects invalid identifiers, unknown
  valuation targets, self-valuations, and non-positive rates.
- A live web API check created `GC` and a manual `GC -> CAD` valuation without
  bypassing the core service.
- Spending settings now expose a responsive unit registry and valuation editor;
  its desktop-size layout and accessible controls were verified in the running
  app.
- Headline period summaries expose included/excluded Activity counts, missing
  unit paths, native excluded totals, and a coverage ratio. A regression test
  proves an unvalued `POINT` posting is excluded visibly rather than converted
  to zero.
- Spending transaction rows use registered custom/reward display precision. A
  mixed-unit composite displays each child Activity's native amount instead of
  inventing a scalar parent total.
- A fresh-database snapshot fixture preserves unit identity, display metadata,
  exact native Decimal text, effective-dated valuation provenance, and account
  and Activity unit references.
- Spending settings export a versioned, source-agnostic JSON bundle through the
  existing unit and valuation read APIs. Import is review-first and uses the
  existing create APIs only after confirmation; it preserves exact rate text and
  provenance, orders unit dependencies, matches stable identities on retry, and
  rejects conflicting definitions rather than silently merging them.

## Moze reward-unit valuation policy

The representative migration uses a conservative redemption baseline dated
2026-08-29. These rates support converted Spending reports but remain excluded
from net worth. Promotional transfer bonuses and aspirational flight/hotel
values are not treated as CAD cash value.

Provider policy is strict: reward/custom-unit pairs are manual assets even when
no rate is currently available. Generic currency discovery cannot register or
later downgrade them to Yahoo Finance. In the representative dataset, CNY/CAD is
the only Yahoo-backed FX asset; every reward pair is `MANUAL`.

| Unit   | Identity                 | CAD per point | Basis                                                                                                              |
| ------ | ------------------------ | ------------: | ------------------------------------------------------------------------------------------------------------------ |
| `MR`   | Amex Membership Rewards  |          0.01 | Official Canadian statement-credit rate: 1,000 points = CAD 10                                                     |
| `PTS`  | PC Optimum               |         0.001 | Official standard redemption: 10,000 points = CAD 10                                                               |
| `MPTS` | MBNA Rewards World Elite |  0.0083333333 | Conservative official cash redemption: 120 points = CAD 1; travel can be 100 points = CAD 1                        |
| `SCN`  | Scene+                   |          0.01 | Official standard grocery/travel redemption: 1,000 points = CAD 10                                                 |
| `AVN`  | RBC Avion Rewards        |          0.01 | Official flexible travel redemption: 100 points = CAD 1                                                            |
| `TDR`  | TD Rewards               |        0.0025 | Conservative official everyday-purchase redemption: 400 points = CAD 1; eligible travel can have a higher value    |
| `ACP`  | Aeroplan                 |             — | Dynamic flight and offer pricing; Moze's 1:1 Amex transfer is a transfer ratio, not a cash-redemption floor        |
| `ASM`  | Asia Miles               |             — | Corrected from the unrelated online label “Assemble Protocol”; redemption value is dynamic                         |
| `MAR`  | Marriott Bonvoy          |             — | Dynamic hotel pricing; the observed 1.56 Amex transfer included a 30% promotion and is not a permanent point value |
| `VIP`  | VIPorter                 |             — | Porter explicitly varies the points required by fare; no fixed public CAD rate                                     |

Official evidence:
[Amex Membership Rewards](https://www.americanexpress.com/en-ca/benefits/rewards/membership-rewards/pay-balance-with-points/),
[PC Optimum](https://www.pcoptimum.ca/presidents-choice-pcoptimum),
[MBNA Rewards World Elite](https://www.mbna.ca/en/credit-cards/rewards/mbna-rewards-world-elite-mastercard),
[Scene+](https://help.sceneplus.ca/hc/en-ca/articles/46899688484123-How-do-I-earn-and-redeem-Scene-points),
[RBC Avion](https://www.rbcroyalbank.com/credit-cards/travel/avion-rbc-credit-cards.html),
[TD Rewards](https://www.td.com/ca/en/personal-banking/products/credit-cards/pay-off-purchases-td-rewards),
[Amex travel-partner ratios](https://www.americanexpress.com/en-ca/rewards/membership-rewards/travel/airlines/),
[Marriott dynamic redemptions](https://help.marriott.com/s/article/what-redeem-marriott-bonvoy-points-for),
and
[VIPorter redemption terms](https://www.flyporter.com/en-ca/viporter/terms-and-conditions).

The imported Moze conversions are attached to dated transfer records. Moze
stores the multiplier as `target unit -> base unit`, so the neutral mapper
reverses those endpoints for Wealthfolio's `from * rate = to` contract. The
observed pairs independently reconcile to the transaction amounts: CAD to PC
Optimum at 1:1,000, Amex MR to Aeroplan at 1:1, and Amex MR to Marriott at
1:1.56 during the recorded promotion. They remain historical transfer evidence,
not general-purpose CAD valuations.

## Acceptance criteria

- [x] Existing ISO-currency Activities calculate and display unchanged.
- [x] Representative two-character, four-character, and reward-unit codes can be
      registered and used by spending accounts and Activities.
- [x] A composite record may contain child Activities in different units.
- [x] Native-unit totals are available even when conversion is unavailable.
- [x] Missing conversion excludes the amount from converted headline and label
      totals and is surfaced in structured coverage metadata.
- [x] No missing conversion is represented as a converted zero in any report
      projection.
- [x] Manual/imported valuations are effective-dated and auditable.
- [x] Unit display precision is independent from stored Decimal precision.
- [x] Non-positive rates, self-referential configurations, and unknown target
      units are rejected with actionable errors. Bidirectional FX paths are not
      treated as invalid cycles.
- [x] Net-worth inclusion is explicit per custom/reward unit.
- [x] Desktop, web, AI tools, snapshot export, and device sync preserve unit
      identity and native amounts.
- [x] Generic import/export of unit definitions and valuations is available;
      Activity CSV already preserves its native unit code.
- [x] Existing FX and spending tests pass alongside representative custom-unit
      scenarios.

## Non-goals

- Automated market pricing for arbitrary reward programs
- Treating every custom unit as legal tender
- Hiding valuation uncertainty behind a guessed exchange rate
