---
type: Use Case
title: "Refresh terms"
description: "Customer · Refresh terms."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-008"
x-spec-owner: "Sales"
---
# UC-008 · Refresh terms

## Actor and inputs

Customer. A changed basket and its expected revision.

## Successful path

Review revised terms and explicitly refresh every line together. Accept current price and name, preserve quantities and require a separate placement.

## Refusal and ordering

Reject basket_changed first. For each line reject unavailable before unit_changed. Remove incompatible lines before refreshing.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [CMD-003 · RefreshTerms](../commands/cmd-003-refreshterms.md)
- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
