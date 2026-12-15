---
type: Command
title: "ConfirmOrder"
description: "Fulfillment submits a finished preparation, and Sales is asked to check it and confirm the order’s final result."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "CMD-010"
x-spec-owner: "Sales"
---
# CMD-010 · ConfirmOrder

## Intent and authority

This request has no human caller. Sales derives it from [PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md), which Fulfillment publishes when a picker submits a preparation. [Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md) performs the translation. The request asks Sales to check the complete pack and settle the order.

| Input | Meaning |
| --- | --- |
| `order` | The order reference. |
| `revision` | The submission number of the preparation, 1 or higher. Each new submission of the same order carries a higher revision. |
| `lines` | One pack or omission for each order line, keyed by product reference. Each has the same quantity, version and reason as a single progress report. |

Sales accepts the request only from an event with contract version 1 whose source is Fulfillment, received on the Sales subscription. An event with a blank reference, revision 0, no lines or a malformed pack fails before Sales reads the order.

## Admission

Sales records the identifier of each incoming event for its subscription in the same transaction as the effect. A redelivery of the same event does nothing. When processing fails, that record is rolled back with everything else and the event is delivered again.

The revision orders the submissions for one order. Sales ignores a submission whose revision is not higher than the last one it checked, and ignores every submission once the order is final. A submission that Sales sent back for correction must return under a higher revision. [Confirm Order](../workflows/wf-010-confirm-order.md) makes the decision.

## Related concepts

- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
