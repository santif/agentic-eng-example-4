---
type: Command
title: "AnswerWeightProposal"
description: "The customer who owns an order approves or declines one weight proposal."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "CMD-005"
x-spec-owner: "Sales"
---
# CMD-005 · AnswerWeightProposal

## Intent and authority

A weight proposal asks a customer whether to accept a pack that weighs more than the order allows. With this request the customer approves or declines one proposal.

Only a signed-in user with the customer role can send this request, from the orders page or through the customer API. Only the customer who placed the order can answer. Sales takes the customer from the sign-in and treats another customer’s order exactly like an order that does not exist. Both are answered as `not_found`.

The request names the operation `answer`.

| Input | Meaning |
| --- | --- |
| `order` | The order reference. It cannot be blank. |
| `line` | The product reference of the order line. It cannot be blank. |
| `version` | The measurement version. Together with the order and line it identifies one proposal. |
| `approve` | True to accept the proposed weight, false to decline it. It is required and has no default. |

## Admission

A proposal is settled once. The deadline, a withdrawal by the picker and the customer’s answer compete, and the first to be recorded stands. [Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md) makes that decision.

Use a fresh [request key](../rules/br-009-idempotent-intent.md) for a new action. Sending the same answer again with the same key returns the original acknowledgment with the original outcome. Sending a different answer with a used key is refused as `key_reused`. A new key against a settled proposal is refused as `already_resolved`. A refusal leaves the key free.

An accepted request returns an acknowledgment with an identifier, the decision time in milliseconds and the outcome that Sales recorded. The outcome is `Approved`, `Declined` or `Expired`. `Expired` means Sales decided the answer at or after the deadline while the proposal was still pending. The time of the click does not determine the result.

## Related concepts

- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [UC-003 · Answer proposal](../operations/uc-003-answer-proposal.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
