---
type: Command
title: "PlaceOrder"
description: "A customer turns their current basket into an order and chooses whether to allow up to 5% extra weight in advance."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "CMD-004"
x-spec-owner: "Sales"
---
# CMD-004 · PlaceOrder

## Intent and authority

A customer asks Sales to turn the whole basket into one pickup order. Only a signed-in user with the customer role can send this request, from the shop page or through the customer API. The basket and the resulting order are always the caller’s own. Sales takes the customer from the sign-in.

The request names the operation `place`.

| Input | Meaning |
| --- | --- |
| `version` | The basket version the customer last saw. It identifies exactly which basket contents the customer is ordering. |
| `advance` | Optional, false when omitted. True lets the picker pack up to 5% more than requested on lines sold by weight without asking again. |

The customer cannot order part of a basket or choose the advance permission line by line.

## Admission

The version is the concurrency condition. The order is placed only while the basket is still at that version, so the customer never orders contents they have not seen. [Place Order](../workflows/wf-004-place-order.md) makes that decision.

Use a fresh [request key](../rules/br-009-idempotent-intent.md) for a new action. Sending the same request again with the same key returns the original acknowledgment and places no second order. Sending a different version or a different advance choice with a used key is refused as `key_reused`. A refusal leaves the key free.

An accepted request returns an acknowledgment with an identifier and the decision time in milliseconds. The acknowledgment identifier is the reference of the new order.

## Related concepts

- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
