---
type: Domain Event
title: "PickingCorrectionRequested"
description: "Sales could not confirm a submitted revision and asked for one line to be redone."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-012"
x-spec-owner: "Sales"
---
# EV-012 · PickingCorrectionRequested

## What happened

Sales checked a submitted revision and found a line it cannot confirm. The line may be:

- missing from the submission
- still waiting on a pending weight proposal
- older than, or different from, a pack Sales already accepted
- in conflict with a weight decision
- outside the quantity rules of its agreed terms

Sales names the first such line in line ID order and records that it is checking this revision. It also records ProgressChanged for the customer. Each correction names one line. If several lines are wrong, the next submission reveals the next one.

## What it means in Sales

The order has no final amount yet. Until a later revision is confirmed, the customer sees the status "Delayed · checking packed items". Fulfillment reopens only the named line and keeps the replaced pack in the line's history ([R-005](../reactions/r-005-apply-commercial-confirmation.md)).

## Published form

Sales publishes this fact as [PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md).

## Related concepts

- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [EV-010 · ProgressChanged](ev-010-progresschanged.md)
