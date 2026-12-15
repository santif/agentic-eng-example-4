---
type: Business Rule
title: "Agreed terms"
description: "Compare the entire displayed offer at placement."
tags: [sales, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "BR-001"
x-spec-owner: "Sales"
---
# BR-001 · Agreed terms

Validate basket revision first, then reject an empty basket. For each product require publication and identical name, unit and price. A version change alone is immaterial. Refresh prices and names explicitly. If the unit changed, remove and reselect the product. A failed attempt preserves all lines. A successful order owns a snapshot.

## Example

A renamed product with the same price requires reconfirmation because the shopper must know what they are ordering.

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
