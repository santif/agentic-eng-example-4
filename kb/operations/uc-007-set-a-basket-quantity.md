---
type: Use Case
title: "Set a basket quantity"
description: "Set the desired total quantity or remove one product."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-007"
x-spec-owner: "Sales"
---
# UC-007 · Set a basket quantity

## Actor and inputs

A customer selects a product and a whole number of pieces or grams. The form carries the current basket version.

## Successful path

Add or update sets the entire quantity at the product's current published terms. Adding two when three are already selected leaves two. Remove sets zero, even for an unavailable product. The refreshed basket shows the new estimate.

## Refusal and ordering

A changed basket must be reread first. A positive quantity requires a published product. Setting a quantity uses the current unit. The store does not convert an old quantity when a product changes its sale unit.

## Related concepts

- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [C-002 · Basket](../concepts/c-002-basket.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [CMD-002 · SetBasketQuantity](../commands/cmd-002-setbasketquantity.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [QRY-001 · GetShop](../queries/qry-001-getshop.md)
