---
type: Query
title: "ListPreparations"
description: "Show open work in creation order."
tags: [fulfillment, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "QRY-006"
x-spec-owner: "Fulfillment"
---
# QRY-006 · ListPreparations

## Scope and result

Show open work in creation order. Only the assigned picker receives line details. Others see availability, progress and takeover eligibility.

## Consistency

The picker identity controls access to work details. Evaluate takeover eligibility at the supplied instant. A new owner or task version can invalidate a command after the list was rendered.

## Related concepts

- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
