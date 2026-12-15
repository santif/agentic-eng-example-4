---
type: Integration Event
title: "AssignmentChanged v1"
description: "Fulfillment announces that a preparation changed; only the order ID is sent."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-004"
x-spec-owner: "Fulfillment"
x-spec-event: "AssignmentChanged"
x-spec-subject: "shop.fulfillment"
---
# IE-004 · AssignmentChanged v1

## Payload

Contract 1 on `shop.fulfillment`, published by Fulfillment from [EV-004](../events/ev-004-assignmentchanged.md).

- ‘order’ — the order ID of the preparation, not blank.

## Who receives it

Only the live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) consumes it. It sends a hint to every active picker session. Sales ignores it. The reactions linked below produce this message rather than consume it.

## Delivery and duplicates

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
