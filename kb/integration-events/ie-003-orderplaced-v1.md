---
type: Integration Event
title: "OrderPlaced v1"
description: "Versioned OrderPlaced payload for subscribers."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-003"
x-spec-owner: "Sales"
x-spec-event: "OrderPlaced"
x-spec-subject: "shop.sales"
---
# IE-003 · OrderPlaced v1

## Payload and delivery

Version 1 on shop.sales. Producers include an explicit advance field on every line. Readers treat a missing legacy value as false. Payload fields after kind are ‘order’, ‘customer’, ‘lines’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Sales translates its local OrderPlaced fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-011 · StartPreparation](../commands/cmd-011-startpreparation.md)
- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
