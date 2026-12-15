---
type: Business Rule
title: "Advance consent"
description: "An optional checkout choice authorizes up to 5% extra on each weighed item in that order."
tags: [sales, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:48:47Z" }
x-spec-id: "BR-007"
x-spec-owner: "Sales"
---
# BR-007 · Advance consent

Without advance consent, every pack above the requested weight needs a decision. With consent, compare each pack separately with 105% of its requested weight. Equality qualifies. Never round the limit up or transfer unused allowance to another item. The choice has no effect on pieces or future orders.

Show the amount for the greatest whole gram allowed, capped at 1,000,000 g. A valid pack above the agreed limit needs a separate decision. Decline or expiry omits the item. After a successful withdrawal the original allowance still applies to a replacement.

## Example

For 750 g the exact limit is 787.5 g. At $4.50 per kilogram, 787 g costs $3.54. A pack of 788 g needs a decision. For 800 g, exactly 840 g qualifies and 841 g needs a decision.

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
