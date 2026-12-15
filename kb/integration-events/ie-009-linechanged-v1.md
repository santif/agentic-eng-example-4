---
type: Integration Event
title: "LineChanged v1"
description: "Versioned LineChanged payload for subscribers."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-009"
x-spec-owner: "Fulfillment"
x-spec-event: "LineChanged"
x-spec-subject: "shop.fulfillment"
---
# IE-009 · LineChanged v1

## Payload and delivery

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘line’, ‘packed’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Fulfillment translates its local LineChanged fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-009 · RecordProgress](../commands/cmd-009-recordprogress.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
