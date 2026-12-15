---
type: Domain Event
title: "ProgressChanged"
description: "The customer's view of an order changed because Sales accepted a line or requested a correction."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-010"
x-spec-owner: "Sales"
---
# EV-010 · ProgressChanged

## What happened

Sales recorded something about an order that changes what its customer sees. There are two causes:

- Sales accepted a line reported by Fulfillment and stored it as the latest pack for that line.
- Sales could not confirm a submitted revision and requested a correction. The fact is recorded together with PickingCorrectionRequested.

Sales does not record this fact for stale line reports it ignores, or for anything that arrives after the order is final.

## What it means in Sales

The fact carries the order and the customer. The estimate may have changed. After a correction, the order status shows "Delayed · checking packed items". The final amount is not part of this fact. It appears only with OrderReadyForPickup or OrderUnfulfilled.

## Published form

Sales publishes this fact as [ProgressChanged v1](../integration-events/ie-010-progresschanged-v1.md).

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [IE-010 · ProgressChanged v1](../integration-events/ie-010-progresschanged-v1.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [EV-012 · PickingCorrectionRequested](ev-012-pickingcorrectionrequested.md)
- [EV-013 · OrderReadyForPickup](ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](ev-014-orderunfulfilled.md)
