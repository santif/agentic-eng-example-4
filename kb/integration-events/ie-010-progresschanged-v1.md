---
type: Integration Event
title: "ProgressChanged v1"
description: "Sales tells the order's customer to reread the order's progress."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-010"
x-spec-owner: "Sales"
x-spec-event: "ProgressChanged"
x-spec-subject: "shop.sales"
---
# IE-010 · ProgressChanged v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-010](../events/ev-010-progresschanged.md).

- ‘order’ — the order ID, not blank.
- ‘customer’ — the subject ID of the order's owner, not blank.

## Who receives it

Only the live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) consumes it. It sends a hint only to the customer's sessions. Fulfillment ignores it. R-004 produces this message rather than consuming it.

## Delivery and duplicates

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
