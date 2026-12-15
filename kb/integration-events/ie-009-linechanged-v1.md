---
type: Integration Event
title: "LineChanged v1"
description: "Fulfillment reports one settled line so that Sales can check it and update progress."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "IE-009"
x-spec-owner: "Fulfillment"
x-spec-event: "LineChanged"
x-spec-subject: "shop.fulfillment"
---
# IE-009 · LineChanged v1

## Payload

Contract 1 on `shop.fulfillment`, published by Fulfillment from [EV-009](../events/ev-009-linechanged.md).

- ‘order’, ‘line’ — the order ID and product ID, not blank.
- ‘packed’ —
  - ‘quantity’ — a whole decimal string. It is in grams for a kg line and in pieces for a piece line. Zero means the line was omitted, declined or expired.
  - ‘version’ — the measurement version, at least 1.
  - ‘reason’ — empty when the quantity is above zero. When the quantity is zero, it has 1 to 128 UTF-8 bytes, such as `Declined`, `Expired` or the picker's reason.

## Who receives it

- Sales ([R-004](../reactions/r-004-validate-progress-and-submission.md)) checks the line and records progress through [CMD-009](../commands/cmd-009-recordprogress.md) and [WF-009](../workflows/wf-009-record-progress.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to picker sessions.

## Delivery and duplicates

Sales ignores a line report that is not newer than the pack it already holds, and any report for a final order. Sales refuses a newer report that breaks the line rules. Such a message is retried and then parked.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-009 · RecordProgress](../commands/cmd-009-recordprogress.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
- [IE-011 · PickingSubmitted v1](ie-011-pickingsubmitted-v1.md)
