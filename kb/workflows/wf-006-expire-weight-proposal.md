---
type: Workflow
title: "Expire Weight Proposal"
description: "Sales rechecks one proposal under the order lock and expires it only if it is still pending at or past its deadline."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:07:56Z" }
x-spec-id: "WF-006"
x-spec-owner: "Sales"
---
# WF-006 · Expire Weight Proposal

## Input

The workflow starts when the deadline sweep of [Sweep deadlines](../reactions/r-007-sweep-deadlines.md), the operator’s catch-up or the consent observer sends [ExpireWeightProposal](../commands/cmd-006-expireweightproposal.md) with a [Proposal identity](../values/vo-004-proposal-identity.md). The sweep and the catch-up take their candidates from [ListDueProposals](../queries/qry-005-listdueproposals.md).

Sales treats the candidate as a hint. It reads the order with its proposals, locks the order first and reads the database clock only after it holds the lock. That reading is the [Decision time](../values/vo-005-decision-time.md). The request carries no time of its own, so a delayed sweep decides with the current time.

## Decision and ordering

1. **Order.** If the order does not exist, the workflow ends with no effect.
2. **Proposal.** If the order holds no proposal for that line and version, or the proposal already has an outcome, the workflow ends with no effect. A withdrawal recorded before its measurement counts as an outcome.
3. **Deadline.** If the clock reading is before the deadline, the workflow ends with no effect.
4. **Expire.** Otherwise Sales sets the outcome to `Expired` and stores it together with `WeightProposalResolved` in one transaction. With that commit the proposal leaves the due list.

There are no refusals. Every case that does not expire the proposal is a quiet success, so the caller can repeat the request freely. Sales stores no command acknowledgment for a clock check.

Because the check happens under the order lock, it cannot overlap with the customer’s answer or a withdrawal for the same order. Whichever is decided first stands, as [First resolution](../rules/br-004-first-resolution.md) requires, and the later one finds the proposal settled. Two sweeps that pick the same candidate expire it once.

## Output

When the proposal expires, it leaves the pending state of [Proposal lifecycle](../states/sm-001-proposal-lifecycle.md) in the [Commercial order](../aggregates/agg-003-commercial-order.md), and [WeightProposalResolved](../events/ev-008-weightproposalresolved.md) carries the order, line, version, customer and the outcome `Expired`. In every other case nothing changes and no fact is recorded.

The Sales part ends here. Fulfillment receives the published fact and records the waiting line as omitted. The customer’s estimate values the line at nothing from this point. [Expire a proposal](../operations/uc-013-expire-a-proposal.md) describes the operator’s view of the same step.

For example, a proposal has a deadline of 12:10:00.000. A check decided at 12:09:59.999 changes nothing. A check decided at 12:10:00.000 expires it. If the customer’s approval was recorded at 12:09:59.500, every later check finds it approved and changes nothing.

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
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
