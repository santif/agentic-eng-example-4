---
type: Aggregate
title: "Catalogue offer"
description: "An offer keeps the current selling terms and publication status of one product together."
tags: [sales, aggregates]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "AGG-001"
x-spec-owner: "Sales"
---
# AGG-001 · Catalogue offer

## Consistency boundary

The product identity survives withdrawal and republication. A save replaces the name, sale unit, price and visibility together. It retains the image, keeps the preceding price and advances the offer version. An edit based on an earlier version cannot overwrite the newer offer.

An order keeps its own agreed terms, so a catalogue edit cannot change an existing order.

## Related concepts

- [C-001 · Offer](../concepts/c-001-offer.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
