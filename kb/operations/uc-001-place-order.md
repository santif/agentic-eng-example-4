---
type: Use Case
title: "Place order"
description: "Turn a reviewed basket into an order for pickup."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "UC-001"
x-spec-owner: "Sales"
---
# UC-001 · Place order

## Actor and inputs

The customer reviews a nonempty basket, including any choice about extra weight. The request identifies the basket version and this checkout attempt.

## Successful path

Place the order. Sales records the agreed terms, clears the basket and returns the order reference. The browser opens the orders tab. The order can already say Preparing while the store is still adding it to the picking queue.

## Refusal and ordering

An outdated basket takes precedence over an empty one. Sales checks each product for availability and then changed terms. A refusal leaves the selection intact. After a lost reply, repeat the original request with its original key.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [UC-005 · Choose flexibility](uc-005-choose-flexibility.md)
- [CMD-004 · PlaceOrder](../commands/cmd-004-placeorder.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
