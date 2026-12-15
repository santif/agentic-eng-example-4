---
type: Aggregate
title: "Customer basket"
description: "One customer's basket has one version covering all selected products."
tags: [sales, aggregates]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "AGG-002"
x-spec-owner: "Sales"
---
# AGG-002 · Customer basket

## Consistency boundary

Each product has at most one line with its quantity and selected terms. A change to any line, a refresh or placement advances the basket version. Two competing edits based on the same version cannot both replace the selection.

Checkout checks all current offers before creating the order and emptying the basket together. A refusal leaves all lines and the version intact. The advance choice belongs to this purchase and does not persist as a basket preference.

## Related concepts

- [C-002 · Basket](../concepts/c-002-basket.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
