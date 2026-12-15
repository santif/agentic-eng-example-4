---
type: Workflow
title: "Edit Offer"
description: "Sales checks the price, name and version of an offer edit, then stores the next version of the offer and announces the change."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "WF-001"
x-spec-owner: "Sales"
---
# WF-001 · Edit Offer

## Input

The workflow starts when a merchant sends [EditOffer](../commands/cmd-001-editoffer.md) with an offer reference, the version they last saw, a name, a unit, a price and the published choice. An empty reference asks for a new offer.

For a new request Sales reads the stored offer with that reference, if there is one. It locks that offer until the workflow ends, so two edits of the same offer are decided one after the other.

## Decision and ordering

1. **Replay.** If the merchant already had this request accepted under the same idempotency key, Sales returns the original acknowledgment and stops. The same key with different content is refused as `key_reused`.
2. **Price.** The price must be a valid [Money](../values/vo-001-money.md): above 0, at most 1,000,000 and with at most two decimal places. Otherwise the edit is refused as `invalid_offer`.
3. **Name.** Sales removes spaces around the name. The result must be 1 to 80 bytes long. Otherwise the edit is refused as `invalid_offer`.
4. **Version.** The version in the request must equal the stored version, or 0 when no offer is stored. A request that names a reference Sales does not know is refused even at version 0. Both cases are refused as `offer_changed`.
5. **Next offer.** Sales builds the offer from the request.
   - A new offer receives a fresh reference, the default product picture and no previous price.
   - An edit keeps its reference and picture. Its previous price becomes the price it had before this edit, even when the price did not change.
   - In both cases the version becomes the requested version plus one.
6. **Commit.** Sales stores the offer, records the acknowledgment and records `OfferChanged` in one transaction.

The first refusal ends the workflow and nothing is stored. A request with a price of 0 and a stale version is therefore refused as `invalid_offer`.

The unit is not checked against the stored offer. A merchant can change an offer from weight to pieces. Baskets that hold the product in the old unit are then refused at refresh and at checkout until the customer removes the line or sets a quantity under the new terms.

## Output

The merchant receives an acknowledgment with an identifier and the decision time. For a new offer the identifier is the new offer reference.

The [Catalogue offer](../aggregates/agg-001-catalogue-offer.md) is at its next version, and [OfferChanged](../events/ev-001-offerchanged.md) carries the offer reference and whether it is published. Sales publishes that fact after the commit, and open merchant and customer pages read the catalogue again.

The workflow ends here. It does not touch baskets or orders. Basket lines keep the terms they captured, following [Agreed terms](../rules/br-001-agreed-terms.md), and the customer sees changes to those terms in the basket. Placed orders keep their frozen terms for good. An offer is never deleted. Unpublishing hides it from customers and leaves it in the merchant’s list.

For example, the merchant edits grapes at version 1 from $4.50 to $5.00. The offer moves to version 2 with a previous price of $4.50. A second request that still names version 1 is refused as `offer_changed`.

## Related concepts

- [CMD-001 · EditOffer](../commands/cmd-001-editoffer.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [VO-001 · Money](../values/vo-001-money.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [AGG-001 · Catalogue offer](../aggregates/agg-001-catalogue-offer.md)
