---
type: Aggregate
title: "Customer basket"
description: "The account owns a versioned selection."
tags: [sales, aggregates]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "AGG-002"
x-spec-owner: "Sales"
---
# AGG-002 · Customer basket

## Consistency boundary

The account owns a versioned selection. Checkout checks every current offer and consumes that version once. Only this checkout can grant advance permission.

## Related concepts

- [C-002 · Basket](../concepts/c-002-basket.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
