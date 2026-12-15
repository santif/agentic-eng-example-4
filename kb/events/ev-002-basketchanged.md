---
type: Domain Event
title: "BasketChanged"
description: "A customer set a quantity or refreshed terms."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-002"
x-spec-owner: "Sales"
---
# EV-002 · BasketChanged

## Business fact

A customer set a quantity or refreshed terms. Only that customer’s shopping views need the new basket and estimate.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [IE-002 · BasketChanged v1](../integration-events/ie-002-basketchanged-v1.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
