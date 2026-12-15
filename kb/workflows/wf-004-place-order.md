---
type: Workflow
title: "Place Order"
description: "Check the version, reject an empty basket, then compare each line with the catalogue."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-004"
x-spec-owner: "Sales"
---
# WF-004 · Place Order

## Input

Customer selects the current basket version and optional advance permission.

## Decision and ordering

Check the version, reject an empty basket, then compare each line with the catalogue. Freeze terms and permission only on weighed lines. Create one order and clear the basket atomically.

## Output

Return the cleared basket and new order in the preparing state, with no pack, proposal or final total. `OrderPlaced` contains every frozen line and starts preparation. A stale, empty or changed basket produces no order. An unavailable offer also blocks checkout.

## Related concepts

- [CMD-004 · PlaceOrder](../commands/cmd-004-placeorder.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [UC-005 · Choose flexibility](../operations/uc-005-choose-flexibility.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
