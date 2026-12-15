---
type: Reaction
title: "Admit a preparation"
description: "Fulfillment opens one unassigned preparation for each placed order."
tags: [fulfillment, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "R-001"
x-spec-owner: "Fulfillment"
---
# R-001 · Admit a preparation

## Trigger

The Fulfillment subscription receives [OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md) on `shop.sales`.

## Effect

If the order has no preparation yet, Fulfillment [starts one](../workflows/wf-011-start-preparation.md) with the order's lines and their agreed terms, including the advance permission on each kg line. The new preparation has no picker, every line is available, and its version and revision are 0. Its time in the queue starts when Fulfillment handles the message, not when the order was placed. In the same transaction Fulfillment records [AssignmentChanged](../events/ev-004-assignmentchanged.md), so pickers see the new work in the queue.

## Repeated, late and invalid messages

- A redelivery of the same event is recorded once and applied once.
- Any further OrderPlaced for an order that already has a preparation changes nothing and records no fact. A claim, packed lines and outstanding decisions survive.
- A malformed placement never creates a preparation. A message without `advance` on a line is set aside at once. Other invalid content, such as `advance` on a piece line, is tried up to five times and then parked for `delivery:retry`.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
- [IE-004 · AssignmentChanged v1](../integration-events/ie-004-assignmentchanged-v1.md)
- [CMD-011 · StartPreparation](../commands/cmd-011-startpreparation.md)
- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [R-010 · Deliver a published fact](r-010-deliver-a-published-fact.md)
