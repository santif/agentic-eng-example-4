---
type: Domain Concept
title: "Offer"
description: "A product and the terms under which the store offers it for sale."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:47:47Z" }
x-spec-id: "C-001"
x-spec-owner: "Sales"
---
# C-001 · Offer

An offer gives a product a name, a unit of sale and a price in US dollars. A merchandiser can keep it unpublished, publish it, withdraw it and publish it again under the same product identity. Customers can add only published products to a basket.

Each save counts as an edit, even when it restores a previous price. The editor shows the price from the preceding save. A customer's order keeps the terms agreed at checkout.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [AGG-001 · Catalogue offer](../aggregates/agg-001-catalogue-offer.md)
- [VO-001 · Money](../values/vo-001-money.md)
