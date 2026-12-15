---
type: Domain Concept
title: "Decimal quantity"
description: "An exact business value independent of spelling."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "C-016"
x-spec-owner: "Shared"
---
# C-016 · Decimal quantity

Quantities are whole mathematical units. Prices are positive USD rates to at most two fractional places after normalization. Preserve decimal precision for arithmetic, normalize equivalent spellings before comparing retries and round only monetary lines.

## Related concepts

- [ADR-005 · Exact units and consent](../decisions/adr-005-exact-units-and-consent.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
- [VO-003 · Piece count](../values/vo-003-piece-count.md)
