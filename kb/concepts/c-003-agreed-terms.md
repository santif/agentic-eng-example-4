---
type: Domain Concept
title: "Agreed terms"
description: "The purchase terms fixed for each product when the customer places the order."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "C-003"
x-spec-owner: "Sales"
---
# C-003 · Agreed terms

Each ordered product keeps its name, unit, price in US dollars and requested quantity. Products sold by the kilogram use whole grams. Products sold by the piece use whole pieces. Each weighed product also records whether the customer allowed extra weight at checkout.

A new catalogue price applies to future purchases. The amount due on an existing order can still change with the quantity supplied at the agreed price.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [C-004 · Commercial order](c-004-commercial-order.md)
