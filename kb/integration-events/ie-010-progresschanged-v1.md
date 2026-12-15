---
type: Integration Event
title: "ProgressChanged v1"
description: "Versioned ProgressChanged payload for subscribers."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-010"
x-spec-owner: "Sales"
x-spec-event: "ProgressChanged"
x-spec-subject: "shop.sales"
---
# IE-010 · ProgressChanged v1

## Payload and delivery

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘customer’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Sales translates its local ProgressChanged fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
