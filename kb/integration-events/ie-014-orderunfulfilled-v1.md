---
type: Integration Event
title: "OrderUnfulfilled v1"
description: "Versioned OrderUnfulfilled payload for subscribers."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-014"
x-spec-owner: "Sales"
x-spec-event: "OrderUnfulfilled"
x-spec-subject: "shop.sales"
---
# IE-014 · OrderUnfulfilled v1

## Payload and delivery

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘revision’, ‘customer’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Sales translates its local OrderUnfulfilled fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-021 · ClosePreparation](../commands/cmd-021-closepreparation.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
