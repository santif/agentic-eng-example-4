---
type: Business Rule
title: "Pack suitability"
description: "A picker records an allowed quantity or explains why the item is omitted."
tags: [fulfillment, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:48:47Z" }
x-spec-id: "BR-003"
x-spec-owner: "Fulfillment"
---
# BR-003 · Pack suitability

For pieces, supply any whole count from one through the requested count. More pieces are refused. For goods sold by weight, supply whole grams from 90% of the request through the authorized limit, including both endpoints. Below the minimum the picker must try again or omit the item. Above the limit the picker waits for a decision about that exact pack.

Zero records an omission and requires a nonblank reason of at most 128 bytes. A waiting pack stays fixed. After approval the picker can record the exact weight or omit the item with a reason. A recorded result stands unless Sales requests a correction.

## Example

For 750 g, the minimum is 675 g. For 751 g, the minimum is 676 g because 675.9 g cannot be supplied in whole grams. Approval for 810 g never covers 809 g.

# Examples
Whole grams offered against 750 g without advance permission.

| Input | Result |
| --- | --- |
| 674 | reject |
| 675 | pack |
| 676 | pack |
| 749 | pack |
| 750 | pack |
| 751 | ask |

## Related concepts

- [AC-003 · Pack decision](../computations/ac-003-pack-decision.md)
- [ADR-005 · Exact units and consent](../decisions/adr-005-exact-units-and-consent.md)
- [BR-007 · Advance consent](br-007-advance-consent.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
- [VO-003 · Piece count](../values/vo-003-piece-count.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
