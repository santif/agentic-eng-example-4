---
type: Domain Event
title: "OrderReadyForPickup"
description: "Sales confirmed a revision with at least one packed line and fixed the final amount."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-013"
x-spec-owner: "Sales"
---
# EV-013 · OrderReadyForPickup

## What happened

Sales accepted every line of a submitted revision, and at least one line has a quantity above zero. The submitted packs replace the progress Sales had recorded, and the order becomes final. The [receipt](../concepts/c-007-receipt.md) total is fixed at that moment. For each line, Sales multiplies the price by the quantity, using kilograms (grams ÷ 1000) for kg lines and pieces for piece lines. It rounds that line amount half up to the cent. The total is the sum of the line amounts, and zero lines add nothing.

## What it means in Sales

The customer sees "Ready for pickup" and the exact total. The result is final. Later submissions, line reports or proposal messages for the order change nothing. Payment and handover are outside this system.

## Published form

Sales publishes this fact as [OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md). Fulfillment [closes the matching preparation](../reactions/r-005-apply-commercial-confirmation.md).

## Related concepts

- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [EV-010 · ProgressChanged](ev-010-progresschanged.md)
