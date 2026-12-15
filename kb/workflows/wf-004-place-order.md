---
type: Workflow
title: "Place Order"
description: "Sales checks the basket against the catalogue, freezes its lines into a new order and empties the basket in one step."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "WF-004"
x-spec-owner: "Sales"
---
# WF-004 · Place Order

## Input

The workflow starts when a customer sends [PlaceOrder](../commands/cmd-004-placeorder.md) with the basket version they last saw and, optionally, the advance permission.

For a new request Sales reads the customer’s basket, the offers for all of its lines and the database clock. It locks the basket until the workflow ends and holds those offers steady, so a merchant’s edit of one of them waits until checkout commits.

## Decision and ordering

1. **Replay.** If the customer already had this request accepted under the same idempotency key, Sales returns the original acknowledgment and stops. No second order is placed. The same key with different content is refused as `key_reused`.
2. **Version.** The version in the request must equal the basket version. Otherwise checkout is refused as `basket_changed`.
3. **Contents.** The basket must hold at least one line. Otherwise checkout is refused as `empty_basket`.
4. **Each line, in product reference order.**
   - The offer must exist and be published. Otherwise checkout is refused as `unavailable`.
   - The offer’s name, unit and price must equal the terms captured in the line. Otherwise checkout is refused as `terms_changed`.
5. **Order.** Sales creates one order for the customer with a fresh reference and the clock reading as its placement time. Every basket line becomes an order line with its captured name, unit, price and requested quantity. The advance permission is written onto each line sold by weight and is always off for lines sold by the piece, as [Advance consent](../rules/br-007-advance-consent.md) requires. The order starts in preparation with no packs, no proposals and no total.
6. **Basket.** Sales empties the basket and advances its version by one.
7. **Commit.** Sales stores the order and the basket, records the acknowledgment and records `OrderPlaced` in one transaction.

The first refusal ends the workflow. No new order is created and the basket keeps its lines and version. Checkout never updates terms on the customer’s behalf. After `terms_changed` the customer can refresh names and prices. A change of unit needs a new selection.

## Output

The customer receives an acknowledgment with an identifier and the decision time. The identifier is the reference of the new [Commercial order](../aggregates/agg-003-commercial-order.md). The [Customer basket](../aggregates/agg-002-customer-basket.md) is empty and one version higher. Checkout records no separate basket fact.

[OrderPlaced](../events/ev-003-orderplaced.md) carries the order reference, the customer and every frozen line. From this moment the order’s terms follow [Agreed terms](../rules/br-001-agreed-terms.md): later catalogue edits do not reach them, and the customer’s next order does not inherit this order’s advance permission.

The Sales part ends here and the order waits. Fulfillment receives the published fact and starts a preparation for a picker. Sales next hears about the order when the picker reports a pack, an omission or an excess weight.

For example, a basket at version 3 holds 750 g of grapes and 2 avocados, and the customer allows the advance. The order holds grapes with the permission and avocados without it. The basket is empty at version 4.

## Related concepts

- [CMD-004 · PlaceOrder](../commands/cmd-004-placeorder.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [UC-005 · Choose flexibility](../operations/uc-005-choose-flexibility.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
