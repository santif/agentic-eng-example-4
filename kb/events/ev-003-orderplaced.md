---
type: Domain Event
title: "OrderPlaced"
description: "Sales accepted a versioned basket and fixed its terms."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-003"
x-spec-owner: "Sales"
---
# EV-003 · OrderPlaced

## Business fact

Sales accepted a versioned basket and fixed its terms. Open a preparation once. This fact carries the line snapshot even if catalogue prices change before consumption.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
