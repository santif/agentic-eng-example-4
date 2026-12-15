---
type: Business Rule
title: "Advance consent"
description: "Explicit checkout consent raises each weighed limit independently."
tags: [sales, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "BR-007"
x-spec-owner: "Sales"
---
# BR-007 · Advance consent

Absent consent requires approval for any excess. At checkout copy the preference into each kilogram line only. With permission, pack when actual times 100 is at most requested times 105. Never round the cap up. Show the maximum charge for the greatest whole gram allowed. Cap the displayed maximum at the largest valid input of 1,000,000 grams. Larger eligible packs follow the ordinary proposal path. A decline or expiry omits the line. A withdrawal permits a new pack within the original allowance. On piece-only orders the flag has no effect.

## Example

For 750 g, 787.5 g is the exact cap. A 787 g pack costs $3.54 at $4.50 per kilogram. A 788 g pack still requires a decision.

# Examples

Whole grams offered against 750 g with advance permission.

| Input | Result |
| --- | --- |
| 675 | pack |
| 750 | pack |
| 751 | pack |
| 786 | pack |
| 787 | pack |
| 788 | ask |
| maximum | 3.54 |

## Related concepts

- [AC-005 · Flexible pack decision](../computations/ac-005-flexible-pack-decision.md)
- [ADR-005 · Exact units and consent](../decisions/adr-005-exact-units-and-consent.md)
- [BR-003 · Pack suitability](br-003-pack-suitability.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [UC-005 · Choose flexibility](../operations/uc-005-choose-flexibility.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
