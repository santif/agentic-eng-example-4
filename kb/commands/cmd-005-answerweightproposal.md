---
type: Command
title: "AnswerWeightProposal"
description: "Authenticated owner supplies a proposal identity and an explicit approval or decline."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-005"
x-spec-owner: "Sales"
---
# CMD-005 · AnswerWeightProposal

## Intent and authority

Authenticated owner supplies a proposal identity and an explicit approval or decline.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [UC-003 · Answer proposal](../operations/uc-003-answer-proposal.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
