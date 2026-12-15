---
type: Use Case
title: "Answer proposal"
description: "Customer · Answer proposal."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-003"
x-spec-owner: "Sales"
---
# UC-003 · Answer proposal

## Actor and inputs

Customer. Own order, product, measurement version and explicit approval or decline.

## Successful path

Read authoritative time under serialization. Publish exactly one outcome. Return that committed outcome to the caller, including expiry after a late answer. Decline or timeout omits the line and approval permits only this pack.

## Refusal and ordering

Conceal foreign orders as not_found. Then reject unknown_proposal or already_resolved. At the boundary commit expiry even when the request says approve.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [CMD-005 · AnswerWeightProposal](../commands/cmd-005-answerweightproposal.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
