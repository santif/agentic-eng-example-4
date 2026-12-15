---
type: Integration Event
title: "AssignmentChanged v1"
description: "Versioned AssignmentChanged payload for subscribers."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-004"
x-spec-owner: "Fulfillment"
x-spec-event: "AssignmentChanged"
x-spec-subject: "shop.fulfillment"
---
# IE-004 · AssignmentChanged v1

## Payload and delivery

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Fulfillment translates its local AssignmentChanged fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
