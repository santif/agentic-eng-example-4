---
type: Command
title: "EditOffer"
description: "A merchant creates an offer or replaces the name, unit, price and visibility of an existing one."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "CMD-001"
x-spec-owner: "Sales"
---
# CMD-001 · EditOffer

## Intent and authority

A merchant asks Sales to add an offer to the catalogue or to replace the terms of an existing one. Only a signed-in user with the merchant role can send this request, through the browser command endpoint. The customer API refuses it as `forbidden`.

The request names the operation `offer` and supplies every term, because an edit replaces them all.

| Input | Meaning |
| --- | --- |
| `product` | The offer reference. Leave it empty to create an offer. Sales then assigns the reference. |
| `version` | The offer version the merchant last saw. Use 0 for a new offer. |
| `name` | The name shown to customers. |
| `unit` | `kg` for produce sold by weight or `each` for produce sold by the piece. |
| `price` | USD per kilogram or per piece, with at most two decimal places. |
| `published` | Whether customers can see and select the offer. |

A request with a missing or unknown field, or with a price below 0, above 1,000,000 or with more than two decimal places, is rejected as `invalid_input` before Sales considers it.

## Admission

The version is the concurrency condition. The edit applies only while the offer is still at that version, so a merchant working from an old page cannot overwrite a newer edit. [Edit Offer](../workflows/wf-001-edit-offer.md) makes that decision.

Use a fresh [request key](../rules/br-009-idempotent-intent.md) for a new action. Sending the same content again with the same key returns the original acknowledgment and edits nothing. Sending different content with a used key is refused as `key_reused`. A refusal leaves the key free.

An accepted request returns an acknowledgment with an identifier and the decision time in milliseconds. For a new offer the acknowledgment identifier is the new offer reference.

## Related concepts

- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
