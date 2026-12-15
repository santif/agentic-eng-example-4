---
type: Workflow
title: "Withdraw Proposal"
description: "Honor the first resolution."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-008"
x-spec-owner: "Sales"
---
# WF-008 · Withdraw Proposal

## Input

A withdrawal request identifies the frozen measurement.

## Decision and ordering

Require a weighed line and a positive measurement version. Honor the first resolution. Remember an early withdrawal to prevent reopening. A late withdrawal expires the pending proposal.

## Output

Emit `WeightProposalResolved` with `Withdrawn` or `Expired` when a decision is still possible. A withdrawal arriving first records a terminal identity without a weight or deadline. The customer never received a question, so the identity stays out of the order history. A closed order or a proposal that already has an outcome produces no new fact.

## Related concepts

- [CMD-008 · WithdrawProposal](../commands/cmd-008-withdrawproposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
