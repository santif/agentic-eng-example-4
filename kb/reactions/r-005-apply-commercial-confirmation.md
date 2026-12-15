---
type: Reaction
title: "Apply commercial confirmation"
description: "Fulfillment reopens the flagged line for a correction, or closes the preparation after the final result."
tags: [fulfillment, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:15:04Z" }
x-spec-id: "R-005"
x-spec-owner: "Fulfillment"
---
# R-005 · Apply commercial confirmation

## Trigger

The Fulfillment subscription receives one of these messages on `shop.sales`:

- [PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)

## Effect

Each effect applies only while the preparation is submitted and its revision equals the message's revision.

- **Correction:** Fulfillment [reopens the named line](../workflows/wf-020-reopen-line.md). Its settled pack moves to the line's history, and the line becomes available. The other lines keep their packs and cannot be changed. The assignee records or omits the named line, then submits again under the next revision.
- **Ready for pickup or unfulfilled:** Fulfillment [closes the preparation](../workflows/wf-021-close-preparation.md), and it leaves the queue.

Both effects record [AssignmentChanged](../events/ev-004-assignmentchanged.md). Sales owns what the customer sees. The "Delayed · checking packed items" status comes from Sales after a correction, not from this reaction.

## Repeated, late and invalid messages

A message for another revision, or for a preparation that is not submitted, changes nothing. This covers a result for an earlier submission and a repeat after closing. A message for an unknown preparation, or a correction for the active submission that names an unknown line, is refused. A refusal is treated as a delivery failure. The message is tried up to five times about one second apart. Then it is parked for an operator to inspect and replay with `delivery:retry`.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-008 · Preparation](../concepts/c-008-preparation.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [IE-004 · AssignmentChanged v1](../integration-events/ie-004-assignmentchanged-v1.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [CMD-020 · ReopenLine](../commands/cmd-020-reopenline.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [CMD-021 · ClosePreparation](../commands/cmd-021-closepreparation.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
- [R-010 · Deliver a published fact](r-010-deliver-a-published-fact.md)
