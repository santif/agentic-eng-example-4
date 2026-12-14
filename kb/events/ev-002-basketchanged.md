---
type: Integration Event
title: "BasketChanged"
description: "A customer set a quantity or refreshed terms."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-002"
x-spec-owner: "Sales"
x-spec-event: "BasketChanged"
x-spec-subject: "shop.sales"
---
# EV-002 · BasketChanged

## Business fact

A customer set a quantity or refreshed terms. Only that customer’s shopping views need the new basket and estimate.

## Contract

Version 1 on shop.sales. Payload fields after kind are ‘customer’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
