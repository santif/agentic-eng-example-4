---
type: Query
title: "GetShop"
description: "A customer reads the published offers, their own basket with its estimate and their own orders from one consistent snapshot."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "QRY-001"
x-spec-owner: "Sales"
---
# QRY-001 · GetShop

## Scope and result

A signed-in customer reads everything needed to shop: what is on sale, what is in their basket and how their orders stand. Sales takes the customer from the sign-in, so the request cannot name another customer. The market page in the browser and the customer API’s shop resource both use this query.

The result has three parts.

**Offers.** Only published offers, keyed by product reference, each with its name, unit, price, version and picture. The previous price is always blank for a customer. An unpublished offer does not appear at all.

**Basket.** The basket version, which is 0 until the customer’s first change, and one entry for each line in product reference order:

- the name, unit, price and requested quantity captured when the customer selected the product
- the cost of the requested quantity
- the maximum charge. For a line sold by weight this is the price of the largest whole gram within 105% of the request and the 1,000,000 g limit, which is the most the advance permission could cover. For a line sold by the piece it equals the cost.
- a changed mark, set when the offer is no longer published or its name, unit or price differs from the line
- the current published offer, or nothing when it is no longer published

The basket also carries its estimate, which is the sum of the line costs, an overall changed mark and a mark that says whether any line is sold by weight.

**Orders.** The same list that [ListMyOrders](qry-003-listmyorders.md) returns.

Money amounts are text with two decimal places. Other customers’ baskets and orders, unpublished offers and previous prices stay hidden, following [Visibility](../rules/br-006-visibility.md).

For example, a basket holds 750 g of grapes captured at $4.50 per kilogram. The line costs $3.38 and its maximum charge is $3.54, the price of 787 g. If the merchant raises the price to $5.00, the line keeps $4.50 and gains the changed mark until the customer refreshes the terms.

## Consistency

The offers, basket and orders come from one read-only snapshot of committed data, so the parts always agree with each other. The query changes nothing. It does not create a basket and does not settle a late proposal.

The result can be out of date as soon as it is returned. That is safe because every command checks again: a change to the basket must name the version shown here, and checkout refuses a basket whose lines no longer match the catalogue. The changed marks tell the customer beforehand which lines would be refused.

## Related concepts

- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [QRY-003 · ListMyOrders](qry-003-listmyorders.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
