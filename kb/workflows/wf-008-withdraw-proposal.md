---
type: Workflow
title: "Withdraw Proposal"
description: "Sales closes a pending proposal as withdrawn, or as expired once the deadline has passed, and remembers a withdrawal that arrives before its measurement."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "WF-008"
x-spec-owner: "Sales"
---
# WF-008 · Withdraw Proposal

## Input

The workflow starts when Sales receives [WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md) from Fulfillment and [Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md) turns it into [WithdrawProposal](../commands/cmd-008-withdrawproposal.md). The request names an order, a line and a measurement version. It carries no weight.

Sales reads the order with its lines and proposals. It locks the order first and reads the database clock only after it holds the lock.

## Decision and ordering

1. **Duplicate event.** If Sales has already processed this event, the workflow ends with no effect.
2. **Order.** The order must exist. Otherwise processing fails as `missing_order`.
3. **Closed.** If the order is final, the event is ignored.
4. **Line.** The order must contain the line. Otherwise processing fails as `missing_line`. The line must be sold by weight and the version must be 1 or higher. Otherwise processing fails as `invalid_measurement`.
5. **No record yet.** If Sales holds no record for this line and version, the withdrawal has overtaken its measurement. Sales stores a record marked as withdrawn before opening, with no weight and no deadline, and records `WeightProposalResolved` with the outcome `Withdrawn`.
6. **Pending proposal.** If the proposal is pending, Sales compares the clock reading with its deadline. Before the deadline the outcome is `Withdrawn`. At the deadline or later the outcome is `Expired`. Sales stores the outcome and records `WeightProposalResolved`.
7. **Settled.** If the record already has an outcome, the event is ignored. This honours the first resolution, as [First resolution](../rules/br-004-first-resolution.md) requires.
8. **Commit.** Sales stores the change, marks the event as processed and records the fact in one transaction.

An ignored event is marked as processed and produces no fact. A failed event rolls everything back, including that mark. The delivery is then retried about a second later, and after the fifth failed delivery it is set aside for an operator.

## Output

In steps 5 and 6 the [Commercial order](../aggregates/agg-003-commercial-order.md) gains a settled record that follows [Proposal lifecycle](../states/sm-001-proposal-lifecycle.md), and [WeightProposalResolved](../events/ev-008-weightproposalresolved.md) carries the order, line, version, customer and outcome. In the other cases nothing changes.

A record from step 5 protects the order in three ways. The measurement that arrives afterwards is ignored and opens nothing. An answer to it is refused as already resolved. A pack reported under that same version is rejected. The customer was never asked, so [ListMyOrders](../queries/qry-003-listmyorders.md) leaves the record out of the order history. A proposal that was opened and then withdrawn in step 6 stays in the history.

The Sales part ends here. A withdrawal does not block the line. The picker can weigh a different pack, and a new excess under a later version can open a new proposal as long as every earlier one on the line was withdrawn.

For example, a withdrawal for version 1 arrives before its measurement. Sales stores the early record. The measurement for version 1 then arrives and is ignored. A measurement for version 2 opens a normal proposal with its own ten minutes.

## Related concepts

- [CMD-008 · WithdrawProposal](../commands/cmd-008-withdrawproposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
