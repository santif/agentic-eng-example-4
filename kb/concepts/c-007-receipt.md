---
type: Domain Concept
title: "Receipt"
description: "Commercial confirmation of actual supplied lines."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "C-007"
x-spec-owner: "Sales"
---
# C-007 · Receipt

One immutable amount per order. Each visible line includes agreed rate, unit, actual quantity or omission reason and rounded amount. An unfulfilled order records zero and cannot become ready merely because a message is repeated.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [SM-002 · Commercial status](../states/sm-002-commercial-status.md)
