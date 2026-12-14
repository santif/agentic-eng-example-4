---
type: Reaction
title: "Admit a preparation"
description: "Triggered by OrderPlaced."
tags: [fulfillment, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "R-001"
x-spec-owner: "Fulfillment"
---
# R-001 · Admit a preparation

## Trigger

OrderPlaced.

## Effect

Create an unassigned preparation with the frozen commercial lines. Emit AssignmentChanged after the state exists.

## Delays and duplicates

One order ID creates at most one preparation. An existing assignment and its progress survive redelivery.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
