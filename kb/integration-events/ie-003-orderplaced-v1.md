---
type: Integration Event
title: "OrderPlaced v1"
description: "Sales hands a placed order and its fixed line terms to Fulfillment."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "IE-003"
x-spec-owner: "Sales"
x-spec-event: "OrderPlaced"
x-spec-subject: "shop.sales"
---
# IE-003 · OrderPlaced v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-003](../events/ev-003-orderplaced.md).

- ‘order’ — the order ID, not blank.
- ‘customer’ — the customer's subject ID, not blank.
- ‘lines’ — at least one entry, keyed by a nonblank product ID. Each entry has:
  - ‘name’ — nonblank text of 1 to 80 UTF-8 bytes.
  - ‘unit’ — ‘kg’ or ‘each’.
  - ‘price’ — a decimal string with up to two places, above 0 and at most 1,000,000. It is the price per kilogram for ‘kg’ and per piece for ‘each’.
  - ‘requested’ — a whole decimal string from 1 to 1,000,000, in grams for ‘kg’ and in pieces for ‘each’.
  - ‘advance’ — required on every line. It may be ‘true’ only on a ‘kg’ line.

## Who receives it

- Fulfillment ([R-001](../reactions/r-001-admit-a-preparation.md)) opens one preparation through [CMD-011](../commands/cmd-011-startpreparation.md) and [WF-011](../workflows/wf-011-start-preparation.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to every picker session and to the customer's sessions.

## Delivery and duplicates

A line without `advance` cannot be parsed and is set aside at once. A line that sets `advance` on a piece line, has a blank ID, or has an invalid price or quantity fails validation. None of these creates a preparation.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-011 · StartPreparation](../commands/cmd-011-startpreparation.md)
- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
