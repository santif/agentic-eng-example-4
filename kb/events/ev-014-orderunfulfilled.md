---
type: Domain Event
title: "OrderUnfulfilled"
description: "Sales confirmed a revision in which every line ended at zero."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-014"
x-spec-owner: "Sales"
---
# EV-014 · OrderUnfulfilled

## What happened

Sales accepted every line of a submitted revision, and every line has a quantity of zero. A line can be zero because the picker omitted it, or because the customer declined the weight or the proposal expired. The submitted lines replace the progress Sales had recorded, and the order becomes final with nothing to collect.

## What it means in Sales

The customer sees "Unfulfilled". There is nothing to charge and no pickup. The fact itself carries no amount. Later messages for the order change nothing.

## Published form

Sales publishes this fact as [OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md). Fulfillment [closes the matching preparation](../reactions/r-005-apply-commercial-confirmation.md).

## Related concepts

- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [EV-010 · ProgressChanged](ev-010-progresschanged.md)
