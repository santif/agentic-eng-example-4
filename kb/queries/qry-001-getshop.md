---
type: Query
title: "GetShop"
description: "Return published offers, the authenticated basket, its estimate and the same customer’s order history from one snapshot."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "QRY-001"
x-spec-owner: "Sales"
---
# QRY-001 · GetShop

## Scope and result

Return published offers, the authenticated basket, its estimate and the same customer’s order history from one snapshot. Hide previous prices.

## Consistency

The authenticated subject scopes both the basket and order history. The catalogue, basket and orders come from one committed snapshot. A refresh can expose stale terms but cannot accept them for the customer.

## Related concepts

- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [QRY-003 · ListMyOrders](qry-003-listmyorders.md)
