---
type: Integration Event
title: "PickingSubmitted v1"
description: "Versioned PickingSubmitted payload for subscribers."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-011"
x-spec-owner: "Fulfillment"
x-spec-event: "PickingSubmitted"
x-spec-subject: "shop.fulfillment"
---
# IE-011 · PickingSubmitted v1

## Payload and delivery

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘revision’, ‘lines’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Fulfillment translates its local PickingSubmitted fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-010 · ConfirmOrder](../commands/cmd-010-confirmorder.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
