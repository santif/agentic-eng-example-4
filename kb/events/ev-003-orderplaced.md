---
type: Integration Event
title: "OrderPlaced"
description: "Sales accepted a versioned basket and fixed its terms."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T20:18:04Z" }
x-spec-id: "EV-003"
x-spec-owner: "Sales"
x-spec-event: "OrderPlaced"
x-spec-subject: "shop.sales"
---
# EV-003 · OrderPlaced

## Business fact

Sales accepted a versioned basket and fixed its terms. Open a preparation once. This fact carries the line snapshot even if catalogue prices change before consumption.

## Contract

Version 1 on shop.sales. Producers include an explicit advance field on every line. Readers treat a missing legacy value as false. Payload fields after kind are ‘order’, ‘customer’, ‘lines’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
