---
type: Workflow
title: "Answer Weight Proposal"
description: "Hide foreign orders before checking the proposal."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-005"
x-spec-owner: "Sales"
---
# WF-005 · Answer Weight Proposal

## Input

Authenticated owner supplies a proposal identity and an explicit approval or decline.

## Decision and ordering

Hide foreign orders before checking the proposal. Reject unknown or settled versions. Apply the decision to a pending proposal using serialized time. At 600,000 ms expiry wins. Persist that outcome even for a late approval.

## Output

Resolve exactly one proposal and return `WeightProposalResolved`. The receipt carries `Approved`, `Declined` or `Expired`. Preserve the original outcome on a replay using the same key. Refuse another attempt against a settled proposal. A foreign order is indistinguishable from an unknown order.

## Related concepts

- [CMD-005 · AnswerWeightProposal](../commands/cmd-005-answerweightproposal.md)
- [UC-003 · Answer proposal](../operations/uc-003-answer-proposal.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
- [VO-005 · Decision time](../values/vo-005-decision-time.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
