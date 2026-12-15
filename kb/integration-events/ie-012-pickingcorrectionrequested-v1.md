---
type: Integration Event
title: "PickingCorrectionRequested v1"
description: "Versioned PickingCorrectionRequested payload for subscribers."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-012"
x-spec-owner: "Sales"
x-spec-event: "PickingCorrectionRequested"
x-spec-subject: "shop.sales"
---
# IE-012 · PickingCorrectionRequested v1

## Payload and delivery

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘revision’, ‘line’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Sales translates its local PickingCorrectionRequested fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-020 · ReopenLine](../commands/cmd-020-reopenline.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
