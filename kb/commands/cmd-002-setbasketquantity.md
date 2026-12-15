---
type: Command
title: "SetBasketQuantity"
description: "A customer sets the quantity of one product in their own basket, or removes it with zero."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "CMD-002"
x-spec-owner: "Sales"
---
# CMD-002 · SetBasketQuantity

## Intent and authority

A customer asks Sales to put a product in their basket at a given quantity, to change that quantity or to remove the product. Only a signed-in user with the customer role can send this request, from the shop page or through the customer API. The basket is always the caller’s own. Sales takes the customer from the sign-in, and the request cannot name another customer.

The request names the operation `set`.

| Input | Meaning |
| --- | --- |
| `product` | The reference of the offer. It cannot be blank. |
| `quantity` | A whole number from 0 to 1,000,000. It means grams for an offer sold by weight and pieces for an offer sold by the piece. Zero removes the product. |
| `version` | The basket version the customer last saw. A customer who has never changed their basket starts at 0. |

The quantity is the new amount for the product, not an amount to add. It may be sent as a number or as decimal text, so 450, "450" and "450.0" are the same quantity. A fraction, a negative number or a value above 1,000,000 is rejected as `invalid_input` before Sales considers it.

## Admission

The version is the concurrency condition. The change applies only while the basket is still at that version, so two tabs cannot silently overwrite each other. [Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md) makes that decision.

Use a fresh [request key](../rules/br-009-idempotent-intent.md) for a new action. Sending the same quantity again with the same key returns the original acknowledgment and changes nothing, even when 450 is resent as "450.0". Sending a different product, quantity or version with a used key is refused as `key_reused`. A refusal leaves the key free.

An accepted request returns an acknowledgment with an identifier and the decision time in milliseconds. The customer reads the shop again to see the basket and its new version.

## Related concepts

- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
