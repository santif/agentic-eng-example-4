---
type: Aggregate
title: "Catalogue offer"
description: "One product owns its price, unit, publication and version."
tags: [sales, aggregates]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "AGG-001"
x-spec-owner: "Sales"
---
# AGG-001 · Catalogue offer

## Consistency boundary

One product owns its price, unit, publication and version. A stale edit cannot overwrite newer terms. Existing orders keep their agreed snapshot.

## Related concepts

- [C-001 · Offer](../concepts/c-001-offer.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
