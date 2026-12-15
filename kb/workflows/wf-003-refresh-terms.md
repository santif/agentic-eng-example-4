---
type: Workflow
title: "Refresh Terms"
description: "Require the same version, available offers and unchanged units."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-003"
x-spec-owner: "Sales"
---
# WF-003 · Refresh Terms

## Input

Customer supplies the current basket version.

## Decision and ordering

Require the same version, available offers and unchanged units. Replace names and prices together. A refused refresh leaves every line intact.

## Output

Return one new basket version and `BasketChanged`. Preserve quantities and replace the agreed name and price of every line together. A stale basket, unavailable offer or unit change prevents the entire update.

## Related concepts

- [CMD-003 · RefreshTerms](../commands/cmd-003-refreshterms.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
