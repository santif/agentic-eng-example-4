---
type: Domain Concept
title: "Basket"
description: "The selection a customer can edit before placing an order."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:47:47Z" }
x-spec-id: "C-002"
x-spec-owner: "Sales"
---
# C-002 · Basket

A customer has one basket across tabs and devices. Each product appears once. Setting the quantity to three means three in total, even if the basket already contained two. Setting it to zero removes it.

Every accepted change gives the whole basket a new version. Placing an order empties the basket and advances its version. An older tab cannot put the previous selection back by saving a stale edit.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
