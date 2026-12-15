---
type: Business Rule
title: "Pack suitability"
description: "Only a suitable pack or an explained omission can settle a line."
tags: [fulfillment, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "BR-003"
x-spec-owner: "Fulfillment"
---
# BR-003 · Pack suitability

For pieces accept from one through the request. For grams compare actual times 100 with requested times 90 and the applicable upper percentage. Equality qualifies. Excess freezes the exact pack. Zero requires a nonblank reason up to 128 bytes. A frozen unapproved pack must wait. Once approved only that pack or omission is allowed.

## Example

At 750 g requested, 674 g is too light. An assignee may seek a different pack or record an omission. An authorized 810 g pack cannot be exchanged for 809 g.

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
