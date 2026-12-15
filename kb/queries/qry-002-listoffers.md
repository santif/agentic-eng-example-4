---
type: Query
title: "ListOffers"
description: "A merchant reads every offer, including unpublished ones, with its version and previous price."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "QRY-002"
x-spec-owner: "Sales"
---
# QRY-002 · ListOffers

## Scope and result

A signed-in user with the merchant role reads the whole catalogue in the merchant workspace of the browser. The customer API does not offer this query.

The result contains every offer, published or not, keyed and ordered by product reference. Each offer has:

- its name, unit, price and picture
- whether it is published
- its version, which the merchant sends back with an edit, as [Edit an offer](../operations/uc-006-edit-an-offer.md) describes
- its previous price, which is the price the offer had before its most recent edit. It is blank for an offer that has never been edited. It equals the current price when the last edit changed something other than the price.

Offers are never deleted, so an offer a merchant stopped selling remains in this list as unpublished. The query reads no basket and no order.

## Consistency

The query reads committed catalogue data in one step and changes nothing. A newer edit can land right after the read. The merchant is protected by the version: an edit that names an older version is refused, and the merchant reads the list again. [Visibility](../rules/br-006-visibility.md) explains why the previous price and unpublished offers are visible here and not to customers.

## Related concepts

- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
