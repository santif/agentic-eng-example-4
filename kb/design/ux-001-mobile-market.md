---
type: Interaction Design
title: "Mobile market"
description: "Shop by name on a phone, compare current terms and check the basket before ordering."
tags: [sales, design]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:03:27Z" }
x-spec-id: "UX-001"
x-spec-owner: "Sales"
---
# UX-001 · Mobile market

## Interaction

Search produce filters the visible cards as the shopper types. The filter ignores case and surrounding spaces and matches part of a name. Clearing it restores the list. A failed search offers a way to try another name. Each card pairs its price per kilogram or piece with a whole quantity in grams or pieces. A basket shortcut brings the selection into view.

The basket shows requested quantities, line estimates and the overall estimate. A weighed item also shows its maximum with the optional extra allowance. The customer can remove a product, accept changed terms or place the order. An empty basket has no order to submit.

## Recovery and accessibility

A price change leaves the selection in place and shows the new terms. An unavailable product needs removal. For a unit change, remove the old selection and choose a quantity in the new unit. Keep the unit beside its input, preserve an active search during updates and let long names wrap.

## Review scenario

On a narrow screen, search for grapes, choose 750 g and add one avocado. Change the price from a second session. Check which amount is current, refresh terms and place the order. Try a search with no matches and clear it using the keyboard.

## Related concepts

- [ADR-008 · Server-rendered workspaces](../decisions/adr-008-server-rendered-workspaces.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
