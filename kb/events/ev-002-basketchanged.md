---
type: Domain Event
title: "BasketChanged"
description: "A customer changed a basket quantity or refreshed the basket to current catalogue terms."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-002"
x-spec-owner: "Sales"
---
# EV-002 · BasketChanged

## What happened

A customer changed their basket in one of two ways:

- They set the quantity for a product. Zero removes the line.
- They refreshed the basket so that every line takes the current catalogue name and price.

Each accepted change increases the basket version. The fact becomes true when Sales commits the new basket version. Nothing is recorded when Sales refuses the change. A refusal happens when the customer used an outdated basket version, chose a product that is not published, entered a quantity that is not a whole number of grams or pieces, or refreshed a line whose unit has changed.

Placing an order also empties the basket, but Sales records OrderPlaced for that, not BasketChanged.

## What it means in Sales

The fact identifies only the customer. The basket lines, their estimated cost and the maximum charge are read from Sales.

## Published form

Sales publishes this fact as [BasketChanged v1](../integration-events/ie-002-basketchanged-v1.md).

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [IE-002 · BasketChanged v1](../integration-events/ie-002-basketchanged-v1.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
- [EV-003 · OrderPlaced](ev-003-orderplaced.md)
