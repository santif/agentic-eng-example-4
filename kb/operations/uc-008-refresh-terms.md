---
type: Use Case
title: "Refresh terms"
description: "Accept current names and prices for the basket before a separate checkout."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-008"
x-spec-owner: "Sales"
---
# UC-008 · Refresh terms

## Actor and inputs

A customer sees changed terms in the basket and reviews the affected products.

## Successful path

Choose Accept updated terms. The whole basket takes the current names and prices together and retains each requested quantity. Review the result before placing the order.

## Refusal and ordering

A changed basket version blocks refresh. For each product the store checks availability before the sale unit. Remove unavailable products. Remove and select a product again if its unit changed. A failed refresh updates none of the lines.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [CMD-003 · RefreshTerms](../commands/cmd-003-refreshterms.md)
- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
