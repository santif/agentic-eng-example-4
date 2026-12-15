---
type: Integration Event
title: "OfferChanged v1"
description: "Sales announces that an offer changed. Only the product ID and published flag are sent."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-001"
x-spec-owner: "Sales"
x-spec-event: "OfferChanged"
x-spec-subject: "shop.sales"
---
# IE-001 · OfferChanged v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-001](../events/ev-001-offerchanged.md).

- ‘product’ — the offer's product ID, not blank.
- ‘published’ — whether the offer is published after the edit.

The message does not carry the name, unit or price. Never take a price from this message.

## Who receives it

Only the live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) consumes it. It sends a refresh hint to every active merchant or customer session. Fulfillment ignores catalogue changes.

## Delivery and duplicates

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
