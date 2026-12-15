---
type: Domain Event
title: "OrderPlaced"
description: "Sales accepted a customer's basket as an order and fixed the terms of every line."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "EV-003"
x-spec-owner: "Sales"
---
# EV-003 · OrderPlaced

## What happened

Sales accepted the customer's current basket version as an order. Before accepting, Sales checked that the basket had at least one line, that every product was still published, and that each line's name, unit and price still matched the catalogue. If any check fails, the order is refused and the customer must refresh before placing it again.

For each line the order keeps the product name, unit, price and requested quantity. A kg line has its price per kilogram and its quantity in whole grams. A piece line has its price per piece and its quantity in pieces. If the customer allowed extra weight in advance, that permission applies only to kg lines. A piece line never carries it. The order ID is also the identifier in the placement acknowledgment. The basket is emptied in the same transaction.

## What it means in Sales

From this point the line terms are the order's [agreed terms](../concepts/c-003-agreed-terms.md). Later catalogue edits do not change them, and Fulfillment receives the same terms even if prices change before it reads the event. The new order has no packed lines and no weight proposals yet.

## Published form

Sales publishes this fact as [OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md). Fulfillment uses it to [create the preparation](../reactions/r-001-admit-a-preparation.md).

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
- [EV-002 · BasketChanged](ev-002-basketchanged.md)
