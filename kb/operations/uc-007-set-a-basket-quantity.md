---
type: Use Case
title: "Set a basket quantity"
description: "Customer · Set a basket quantity."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-007"
x-spec-owner: "Sales"
---
# UC-007 · Set a basket quantity

## Actor and inputs

Customer. Product, whole quantity, current basket version and an intent key.

## Successful path

Replace the desired quantity with the supplied value at the displayed terms. Zero removes even an unavailable line. Return the next basket revision on refresh.

## Refusal and ordering

Check basket_changed, then unavailable for a positive quantity. Do not silently convert a quantity between pieces and grams.

## Related concepts

- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [C-002 · Basket](../concepts/c-002-basket.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [CMD-002 · SetBasketQuantity](../commands/cmd-002-setbasketquantity.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [QRY-001 · GetShop](../queries/qry-001-getshop.md)
