---
type: Query
title: "ListOffers"
description: "Show merchants all offers, including unpublished entries and previous prices."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "QRY-002"
x-spec-owner: "Sales"
---
# QRY-002 · ListOffers

## Scope and result

Show merchants all offers, including unpublished entries and previous prices. No basket or order is read.

## Consistency

Read the committed catalogue independently of baskets. Use the returned offer version for an edit. A newer write can still cause the command to refuse a stale version.

## Related concepts

- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
