---
type: State Machine
title: "Commercial status"
description: "An order moves from preparation to a final pickup outcome, with a possible delay for corrections."
tags: [sales, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "SM-002"
x-spec-owner: "Sales"
---
# SM-002 · Commercial status

## Transitions

An accepted order starts in Preparing. Several weight proposals can be pending at once. An answer changes the estimate without making the order final.

| Current state | New submission | Result |
| --- | --- | --- |
| Preparing or checking | A requested item is missing, invalid or awaits a decision | Checking, with the affected item flagged for correction |
| Preparing or checking | Complete and valid, with some goods packed | Confirmed and ready for pickup |
| Preparing or checking | Complete and valid, with every item omitted | Confirmed as unfulfilled |

An otherwise complete submission with extra items is refused. The customer sees `Preparing`, `Delayed · checking packed items`, `Ready for pickup` or `Unfulfilled`. Sales ignores submissions at or below the last processed revision. Once confirmed, later messages cannot change the outcome.

## Related concepts

- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
