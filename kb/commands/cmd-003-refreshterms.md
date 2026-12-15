---
type: Command
title: "RefreshTerms"
description: "A customer asks Sales to bring every line of their basket up to the current offer name and price."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "CMD-003"
x-spec-owner: "Sales"
---
# CMD-003 · RefreshTerms

## Intent and authority

A basket line keeps the name, unit and price its offer had when the customer selected it. When a merchant later edits the offer, the customer uses this request to accept the current name and price for every line at once, without changing any quantity.

Only a signed-in user with the customer role can send this request, from the shop page or through the customer API. The basket is always the caller’s own. Sales takes the customer from the sign-in.

The request names the operation `refresh` and supplies one input.

| Input | Meaning |
| --- | --- |
| `version` | The basket version the customer last saw. |

## Admission

The version is the concurrency condition. The refresh applies only while the basket is still at that version. [Refresh Terms](../workflows/wf-003-refresh-terms.md) makes that decision and refuses the whole refresh when any line cannot be updated.

Use a fresh [request key](../rules/br-009-idempotent-intent.md) for a new action. Sending the same version again with the same key returns the original acknowledgment and does not refresh a second time, even if the offers have changed again since. Sending a different version with a used key is refused as `key_reused`. A refusal leaves the key free.

An accepted request returns an acknowledgment with an identifier and the decision time in milliseconds.

## Related concepts

- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
