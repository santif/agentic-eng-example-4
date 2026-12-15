---
type: Functional Requirement
title: "Place a pickup order"
description: "A customer can build a basket, review current prices and place a single pickup order."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-002"
x-spec-owner: "Sales"
---
# FR-002 · Place a pickup order

## Required behavior

A customer chooses whole pieces or grams, checks the estimate and places a pickup order.

## Acceptance

- The basket retains the customer's selected quantities across visits. Setting a quantity replaces the previous one. Zero removes the item.
- A changed basket, an empty basket, an unavailable product or a difference in name, unit or price prevents placement. A refusal preserves the selection.
- The customer can accept current names and prices together. A change of unit requires selecting a quantity in the current unit.
- Success creates one order with the agreed terms, clears the basket and makes the order visible while preparation is still pending.

## Example

A customer selects 750 g of grapes at $4.50 per kg and one $2.00 avocado. The estimate is $5.38. If the avocado price rises to $2.20, the customer can refresh the basket, check the new $5.58 estimate and place the order.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [UX-001 · Mobile market](../design/ux-001-mobile-market.md)
