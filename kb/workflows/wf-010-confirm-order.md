---
type: Workflow
title: "Confirm Order"
description: "Validate every line and the complete set."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-010"
x-spec-owner: "Sales"
---
# WF-010 · Confirm Order

## Input

A submitted preparation carries the complete pack and revision.

## Decision and ordering

Validate every line and the complete set. Request correction and signal delay on a mismatch. Confirm a final amount once, distinguishing pickup from an all-omitted result.

## Output

A valid submission yields exactly one of `OrderReadyForPickup` and `OrderUnfulfilled`. A missing, invalid or pending line yields `PickingCorrectionRequested` for the first affected line and `ProgressChanged` for the customer. Reject extra lines. A final order or old revision emits nothing.

## Related concepts

- [CMD-010 · ConfirmOrder](../commands/cmd-010-confirmorder.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [SM-002 · Commercial status](../states/sm-002-commercial-status.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
