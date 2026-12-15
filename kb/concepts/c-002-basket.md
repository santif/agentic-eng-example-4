---
type: Domain Concept
title: "Basket"
description: "A single editable selection owned by one customer."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "C-002"
x-spec-owner: "Sales"
---
# C-002 · Basket

At most one line exists per product. Editing sets the whole desired quantity. Zero removes it. A revision covers the entire basket across tabs. Placement consumes the basket atomically while retaining its next revision.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
