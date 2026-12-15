---
type: Workflow
title: "Set Basket Quantity"
description: "Reject stale versions."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-002"
x-spec-owner: "Sales"
---
# WF-002 · Set Basket Quantity

## Input

Customer selects a product, expected basket version and whole quantity.

## Decision and ordering

Reject stale versions. Remove on zero. For a positive quantity require a published offer and capture its current terms. Advance the version once.

## Output

Return the updated basket and one `BasketChanged` for its owner. Zero removes a line even when its offer is no longer available. A stale basket, unavailable positive selection or invalid quantity leaves the prior version intact.

## Related concepts

- [CMD-002 · SetBasketQuantity](../commands/cmd-002-setbasketquantity.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
- [VO-003 · Piece count](../values/vo-003-piece-count.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
