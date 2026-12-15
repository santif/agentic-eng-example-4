---
type: Business Rule
title: "Agreed terms"
description: "Placement requires published products whose name, unit and price still match the basket."
tags: [sales, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:48:47Z" }
x-spec-id: "BR-001"
x-spec-owner: "Sales"
---
# BR-001 · Agreed terms

Check the basket version before checking for an empty basket. For each product in key order, check availability before comparing its name, sale unit and price. A changed offer version alone does not block checkout. Rejection preserves the basket. Success fixes the terms on the order and clears the selection.

A refresh accepts current names and prices for all products together. It fails if a product is unavailable or its unit has changed. In that case the shopper can remove the product and select it again. Setting a positive quantity for a published product also takes its current terms, including its current unit.

## Example

An avocado changes from $2.00 to $2.20 and back to $2.00 before checkout. If it is still published with the same name and unit, the customer can order it without refreshing.

## Related concepts

- [BR-008 · Decimal input](br-008-decimal-input.md)
- [C-001 · Offer](../concepts/c-001-offer.md)
- [C-002 · Basket](../concepts/c-002-basket.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [FR-001 · Manage catalogue](../requirements/fr-001-manage-catalogue.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [AGG-001 · Catalogue offer](../aggregates/agg-001-catalogue-offer.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
