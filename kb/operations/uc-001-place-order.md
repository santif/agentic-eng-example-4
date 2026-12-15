---
type: Use Case
title: "Place order"
description: "Customer · Place order."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-001"
x-spec-owner: "Sales"
---
# UC-001 · Place order

## Actor and inputs

Customer. A nonempty reviewed basket, its current version, a new intent key and optional flexibility.

## Successful path

Confirm current terms for every product. Freeze the lines, empty the basket and return the order reference. Show preparing while picking starts asynchronously.

## Refusal and ordering

Check basket_changed before empty_basket, then unavailable before terms_changed per product. Keep every requested quantity on failure.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [UC-005 · Choose flexibility](uc-005-choose-flexibility.md)
- [CMD-004 · PlaceOrder](../commands/cmd-004-placeorder.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
