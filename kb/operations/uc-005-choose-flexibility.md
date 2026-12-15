---
type: Use Case
title: "Choose flexibility"
description: "Customer · Choose flexibility."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-005"
x-spec-owner: "Sales"
---
# UC-005 · Choose flexibility

## Actor and inputs

Customer. A reviewed basket containing one or more weighed products.

## Successful path

Offer a single optional choice at checkout. Apply the cap separately to each weighed line. Show the maximum rounded amount for each. Never apply permission to later orders.

## Refusal and ordering

Missing means ask first. Above the exact cap ask for a new decision. A choice cannot change already agreed lines.

## Related concepts

- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [UC-001 · Place order](uc-001-place-order.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
