---
type: Value Object
title: "Piece count"
description: "A count is a positive whole number up to 1,000,000."
tags: [shared, values]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "VO-003"
x-spec-owner: "Shared"
---
# VO-003 · Piece count

## Meaning and construction

A product sold by the piece uses a whole count from 1 through 1,000,000. A value of 2.0 means two pieces. A value of 2.5 is invalid. Zero has a separate meaning for removal or omission.

A customer who orders three pieces can receive one, two or three. Permission for extra weight cannot increase a piece count.

## Related concepts

- [C-016 · Decimal quantity](../concepts/c-016-decimal-quantity.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
