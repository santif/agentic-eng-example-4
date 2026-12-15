---
type: Domain Concept
title: "Estimate"
description: "The amount the customer currently expects to pay while the order can still change."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:57:01Z" }
x-spec-id: "C-005"
x-spec-owner: "Sales"
---
# C-005 · Estimate

The estimate starts with the quantities requested. For an item still awaiting packing, accepting a heavier pack immediately counts its approved weight. Declining it or letting the proposal expire counts zero. A withdrawn request leaves the requested quantity in the estimate. Once the picker reports a pack or an omission, that result takes precedence.

When the customer considers a pack, both possible totals use the same estimate for all other items. A later shortage can change either total.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [VO-001 · Money](../values/vo-001-money.md)
