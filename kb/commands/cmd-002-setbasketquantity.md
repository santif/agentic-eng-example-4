---
type: Command
title: "SetBasketQuantity"
description: "Customer selects a product, expected basket version and whole quantity."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-002"
x-spec-owner: "Sales"
---
# CMD-002 · SetBasketQuantity

## Intent and authority

Customer selects a product, expected basket version and whole quantity.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
