---
type: Workflow
title: "Expire Weight Proposal"
description: "Recheck state under the lock."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-006"
x-spec-owner: "Sales"
---
# WF-006 · Expire Weight Proposal

## Input

A scheduled pass or operator supplies a candidate proposal identity.

## Decision and ordering

Recheck state under the lock. Ignore unknown, resolved and future candidates. Resolve at or past the deadline and remove the pending index entry in the same transaction.

## Output

Return `WeightProposalResolved` with `Expired` only on the transition from pending to expired. A missing order or a proposal that no longer qualifies produces no fact. A late scheduler cannot reverse an earlier answer.

## Related concepts

- [CMD-006 · ExpireWeightProposal](../commands/cmd-006-expireweightproposal.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
- [VO-005 · Decision time](../values/vo-005-decision-time.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [QRY-005 · ListDueProposals](../queries/qry-005-listdueproposals.md)
