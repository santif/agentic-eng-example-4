---
type: Domain Concept
title: "Receipt"
description: "The customer's final account of the goods supplied and the amount due."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "C-007"
x-spec-owner: "Sales"
---
# C-007 · Receipt

The receipt shows the final amount once Sales has checked the whole preparation. The customer can see the quantity, rate, unit and rounded amount for each packed product. An omitted product shows its reason and a zero amount.

If the store supplies nothing, the receipt shows an unfulfilled order with a zero total. This record confirms what the store prepared. Payment and collection take place outside the shop application.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [SM-002 · Commercial status](../states/sm-002-commercial-status.md)
- [C-017 · Command acknowledgment](c-017-command-acknowledgment.md)
- [C-004 · Commercial order](c-004-commercial-order.md)
