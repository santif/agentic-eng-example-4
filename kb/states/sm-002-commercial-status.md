---
type: State Machine
title: "Commercial status"
description: "Preparing becomes checking after a rejected submission."
tags: [sales, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "SM-002"
x-spec-owner: "Sales"
---
# SM-002 · Commercial status

## Transitions

Preparing becomes checking after a rejected submission. A higher revision can correct it. A confirmed total seals the order. An all-omitted final pack means unfulfilled even when the estimate was positive.

## Related concepts

- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
