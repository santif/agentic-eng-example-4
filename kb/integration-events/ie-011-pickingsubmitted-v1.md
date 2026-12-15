---
type: Integration Event
title: "PickingSubmitted v1"
description: "Fulfillment hands Sales a complete numbered revision of every line for confirmation."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "IE-011"
x-spec-owner: "Fulfillment"
x-spec-event: "PickingSubmitted"
x-spec-subject: "shop.fulfillment"
---
# IE-011 · PickingSubmitted v1

## Payload

Contract 1 on `shop.fulfillment`, published by Fulfillment from [EV-011](../events/ev-011-pickingsubmitted.md).

- ‘order’ — the order ID, not blank.
- ‘revision’ — the submission number, at least 1. It increases with every submission of the preparation.
- ‘lines’ — at least one entry, keyed by a nonblank product ID, with the same ‘quantity’, ‘version’ and ‘reason’ fields as [LineChanged](ie-009-linechanged-v1.md).

## Who receives it

- Sales ([R-004](../reactions/r-004-validate-progress-and-submission.md)) confirms the order or requests a correction through [CMD-010](../commands/cmd-010-confirmorder.md) and [WF-010](../workflows/wf-010-confirm-order.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to picker sessions.

## Delivery and duplicates

Sales ignores a revision that is not higher than the last one it checked, and any revision for a final order. A revision whose known lines are all valid but that adds an unknown line is refused, retried and then parked.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-010 · ConfirmOrder](../commands/cmd-010-confirmorder.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
- [IE-009 · LineChanged v1](ie-009-linechanged-v1.md)
