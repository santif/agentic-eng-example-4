---
type: Value Object
title: "Weight"
description: "A measured weight is a positive whole number of grams, up to 1,000,000."
tags: [shared, values]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:57:01Z" }
x-spec-id: "VO-002"
x-spec-owner: "Shared"
---
# VO-002 · Weight

## Meaning and construction

Customers request whole grams and pickers weigh in the same unit, even when the rate is per kilogram. `450`, `"450.0"` and `"45e1"` denote the same weight. A measured weight starts at 1 g and ends at 1,000,000 g inclusive. A fraction of a gram is invalid.

Zero is a separate instruction to remove a selection or omit an item. The packing rules determine which otherwise valid weights can be supplied.

## Related concepts

- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [C-016 · Decimal quantity](../concepts/c-016-decimal-quantity.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
