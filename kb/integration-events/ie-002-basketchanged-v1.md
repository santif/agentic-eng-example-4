---
type: Integration Event
title: "BasketChanged v1"
description: "Sales announces that one customer's basket changed; only the customer ID is sent."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-002"
x-spec-owner: "Sales"
x-spec-event: "BasketChanged"
x-spec-subject: "shop.sales"
---
# IE-002 · BasketChanged v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-002](../events/ev-002-basketchanged.md).

- ‘customer’ — the customer's subject ID, not blank.

## Who receives it

Only the live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) consumes it. It sends a refresh hint only to that customer's active sessions, which then read the basket again.

## Delivery and duplicates

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
