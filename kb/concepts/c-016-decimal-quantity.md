---
type: Domain Concept
title: "Decimal quantity"
description: "A quantity or rate whose value stays the same across equivalent decimal spellings."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:47:47Z" }
x-spec-id: "C-016"
x-spec-owner: "Shared"
---
# C-016 · Decimal quantity

A quantity of 450, 450.0 or 45e1 means the same 450 whole units. Half a gram or half a piece is invalid. A unit price is a positive dollar amount with at most two fractional digits after trailing zeroes are removed.

An item priced by weight can cost a fraction of a cent before rounding. The store rounds each line amount once and adds the rounded amounts.

## Related concepts

- [ADR-005 · Exact units and consent](../decisions/adr-005-exact-units-and-consent.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
- [VO-003 · Piece count](../values/vo-003-piece-count.md)
