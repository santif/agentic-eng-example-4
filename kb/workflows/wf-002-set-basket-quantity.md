---
type: Workflow
title: "Set Basket Quantity"
description: "Sales checks the basket version, removes the line on zero or captures the current terms of a published offer, and advances the basket by one version."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:15:04Z" }
x-spec-id: "WF-002"
x-spec-owner: "Sales"
---
# WF-002 · Set Basket Quantity

## Input

The workflow starts when a customer sends [SetBasketQuantity](../commands/cmd-002-setbasketquantity.md) with a product reference, a whole quantity and the basket version they last saw.

For a new request Sales reads the customer’s basket and the offer for the selected product. A customer without a basket has an empty one at version 0. Sales locks the basket until the workflow ends, so two changes by the same customer are decided one after the other. It also holds the offer steady, so a merchant’s edit of that offer waits until this change commits.

## Decision and ordering

1. **Replay.** If the customer already had this request accepted under the same idempotency key, Sales returns the original acknowledgment and stops. The same key with different content is refused as `key_reused`.
2. **Version.** The version in the request must equal the basket version. Otherwise the change is refused as `basket_changed`.
3. **Zero.** A quantity of zero removes the product’s line. The decision does not require a published offer, so a customer can remove a product that is no longer on sale. Removing a product that is not in the basket also succeeds.
4. **Positive quantity.** The offer must exist and be published. Otherwise the change is refused as `unavailable`. The quantity must be a whole number from 1 to 1,000,000, read as a [Weight](../values/vo-002-weight.md) in grams for an offer sold by weight and as a [Piece count](../values/vo-003-piece-count.md) for an offer sold by the piece. Outside those bounds the domain refuses `invalid_quantity`. The public input reader rejects an invalid quantity first as `invalid_input`. [Decimal input](../rules/br-008-decimal-input.md) describes which spellings of a number count as whole.
5. **Capture.** Sales sets the product’s line to the requested quantity together with the offer’s current name, unit and price. This replaces an earlier line for the product, including its older terms. The lines of other products keep the terms they already have.
6. **Commit.** Sales advances the basket version by one, stores the basket, records the acknowledgment and records `BasketChanged` in one transaction.

The first refusal ends the workflow. The basket keeps its lines and its version.

## Output

The customer receives an acknowledgment with an identifier and the decision time. The [Customer basket](../aggregates/agg-002-customer-basket.md) is one version higher, including after a removal that found nothing to remove. [BasketChanged](../events/ev-002-basketchanged.md) names the customer, and the customer’s open pages read the basket again.

The workflow ends here. It does not reserve stock and does not create an order. The captured terms stay in the basket until the customer changes the line, refreshes the terms or places the order.

For example, a basket at version 3 holds no grapes. Setting grapes to 450 at version 3 adds 450 g at the current price and moves the basket to version 4. Sending the same change again with a new key and version 3 is refused as `basket_changed`.

## Related concepts

- [CMD-002 · SetBasketQuantity](../commands/cmd-002-setbasketquantity.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
- [VO-003 · Piece count](../values/vo-003-piece-count.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
