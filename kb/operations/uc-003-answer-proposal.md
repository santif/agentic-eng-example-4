---
type: Use Case
title: "Answer proposal"
description: "Accept or decline the extra cost of a particular pack."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-003"
x-spec-owner: "Sales"
---
# UC-003 · Answer proposal

## Actor and inputs

The customer who owns the order selects a pending weight proposal for a particular item and measurement attempt.

## Successful path

Compare the weight, difference in price and two possible totals. Choose approval or decline. The customer sees the result Sales recorded. Approval permits that pack. Decline or expiry omits the item. The estimate changes before the picker finishes.

## Refusal and ordering

A missing or someone else's order appears absent. Sales then checks that the proposal exists and is still pending. If the deadline has arrived when Sales decides, the result is expiry even when the customer pressed Approve.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [CMD-005 · AnswerWeightProposal](../commands/cmd-005-answerweightproposal.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
