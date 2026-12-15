---
type: Business Rule
title: "Settlement"
description: "Sales confirms the final amount only after checking all items in a complete preparation."
tags: [sales, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:48:47Z" }
x-spec-id: "BR-005"
x-spec-owner: "Sales"
---
# BR-005 · Settlement

Only a newer submission for an unfinished order can settle it. Sales checks the requested products, quantities, omissions and any required decisions. An unresolved proposal blocks confirmation. A missing or invalid item calls for a correction. An extra product cannot be included.

Multiply pieces by the price per piece or grams by the price per kilogram divided by 1,000. Round each product amount to cents, rounding a half cent up, then add the rounded amounts. An omission contributes zero. If any product was supplied the order is ready for pickup, even if the total rounds to zero. An order with every product omitted is unfulfilled.

## Example

One avocado costs $2.00. For grapes at $4.50 per kilogram, an approved 810 g pack costs $3.645 before rounding and $3.65 on the receipt. The final total is $5.65.

# Examples
Whole grams of grapes at $4.50 per kg plus one $2.00 avocado.

| Input | Result |
| --- | --- |
| 0 | 2.00 |
| 734 | 5.30 |
| 735 | 5.31 |
| 749 | 5.37 |
| 750 | 5.38 |
| 751 | 5.38 |
| 810 | 5.65 |

## Related concepts

- [AC-004 · Pickup total](../computations/ac-004-pickup-total.md)
- [ADR-005 · Exact units and consent](../decisions/adr-005-exact-units-and-consent.md)
- [C-004 · Commercial order](../concepts/c-004-commercial-order.md)
- [C-005 · Estimate](../concepts/c-005-estimate.md)
- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-016 · Decimal quantity](../concepts/c-016-decimal-quantity.md)
- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [SM-002 · Commercial status](../states/sm-002-commercial-status.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
