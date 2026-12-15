---
type: Workflow
title: "Answer Weight Proposal"
description: "Sales finds the owner’s pending proposal, lets the deadline override a late answer and records the single outcome."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "WF-005"
x-spec-owner: "Sales"
---
# WF-005 · Answer Weight Proposal

## Input

The workflow starts when a customer sends [AnswerWeightProposal](../commands/cmd-005-answerweightproposal.md) with a [Proposal identity](../values/vo-004-proposal-identity.md), made of an order, a line and a measurement version, and an approval or a decline.

For a new request Sales reads the order with its proposals. It locks the order first and reads the database clock only after it holds the lock. That reading is the [Decision time](../values/vo-005-decision-time.md). The customer’s device clock and the time the request was sent play no part.

## Decision and ordering

1. **Replay.** If the customer already had this request accepted under the same idempotency key, Sales returns the original acknowledgment with the original outcome and stops. The same key with a different answer is refused as `key_reused`.
2. **Ownership.** The order must exist and belong to the customer. Otherwise the answer is refused as `not_found`. Sales gives the same refusal in both cases, so nobody can learn whether another customer’s order exists. This is the visibility rule of [Visibility](../rules/br-006-visibility.md).
3. **Proposal.** The order must hold a proposal for that line and version. Otherwise the answer is refused as `unknown_proposal`.
4. **Still pending.** The proposal must have no outcome. A proposal that was approved, declined, expired or withdrawn is refused as `already_resolved`. So is a withdrawal that Sales recorded before the measurement arrived.
5. **Deadline.** Sales compares the clock reading with the proposal’s deadline. Before the deadline the outcome is the customer’s answer, `Approved` or `Declined`. At the deadline or later the outcome is `Expired`, whatever the customer answered.
6. **Commit.** Sales stores the outcome on the proposal, records the acknowledgment with that outcome and records `WeightProposalResolved` in one transaction.

The first refusal ends the workflow and the proposal stays as it was. A late answer is not a refusal. It is accepted, settles the proposal as expired and tells the customer so.

## Output

The customer receives an acknowledgment with an identifier, the decision time and the outcome Sales recorded: `Approved`, `Declined` or `Expired`.

The proposal in the [Commercial order](../aggregates/agg-003-commercial-order.md) has left the pending state of [Proposal lifecycle](../states/sm-001-proposal-lifecycle.md) for good, as [First resolution](../rules/br-004-first-resolution.md) requires. [WeightProposalResolved](../events/ev-008-weightproposalresolved.md) carries the order, line, version, customer and outcome.

The order’s estimate changes at once, before any new pack is reported. An approved line is valued at the proposed weight. A declined or expired line is valued at nothing. [ListMyOrders](../queries/qry-003-listmyorders.md) shows the result.

Fulfillment applies the result only if the same measurement still awaits an answer or withdrawal. After approval the picker must record the approved weight or omit the item. After decline or expiry Fulfillment records the omission and reports it to Sales. A duplicate or late result cannot rewrite a settled item. The picker can submit only once all items are settled. Sales checks that submission before confirming the final amount.

For example, a proposal opens at 12:00:00.000 and its deadline is 12:10:00.000. An approval decided at 12:09:59.999 is recorded as `Approved`. An approval decided at 12:10:00.000 is recorded as `Expired`. In both cases a second answer under a new key is refused as `already_resolved`.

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
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [WF-019 · Apply Weight Decision](wf-019-apply-weight-decision.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
