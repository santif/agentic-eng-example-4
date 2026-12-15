---
type: Workflow
title: "Open Weight Proposal"
description: "Sales checks that a reported weight is a genuine, current excess and opens a ten-minute proposal for the customer."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "WF-007"
x-spec-owner: "Sales"
---
# WF-007 · Open Weight Proposal

## Input

The workflow starts when Sales receives [ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md) from Fulfillment and [Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md) turns it into [OpenWeightProposal](../commands/cmd-007-openweightproposal.md). The request names an order, a line and a measurement version and gives the measured weight in whole grams.

Sales reads the order with its lines, reported packs and proposals. It locks the order first and reads the database clock only after it holds the lock.

## Decision and ordering

1. **Duplicate event.** If Sales has already processed this event, the workflow ends with no effect.
2. **Order.** The order must exist. Otherwise processing fails as `missing_order`.
3. **Closed or known.** If the order is final, or Sales already holds a record for this line and version, the event is ignored. That record may be a pending or settled proposal, or a withdrawal that arrived first.
4. **Line.** The order must contain the line. Otherwise processing fails as `missing_line`.
5. **Genuine excess.** The line must be sold by weight, and the measured weight must be above what the order already allows. The allowance is the requested quantity, or 105% of it when the line carries the advance permission of [Advance consent](../rules/br-007-advance-consent.md). A weight equal to the allowance is not an excess. A report that is not an excess fails as `invalid_measurement`.
6. **Superseded.** The event is ignored when the line already has
   - a reported pack with this version or a later one
   - a proposal with a later version
   - an earlier proposal that is still pending, or that ended in any way other than a withdrawal
7. **Open.** Sales adds a pending proposal to the order with the measured weight and a deadline of the clock reading plus 600,000 ms, which is ten minutes.
8. **Commit.** Sales stores the proposal, marks the event as processed and records `WeightProposalOpened` in one transaction.

An ignored event is marked as processed and produces no fact. A failed event rolls everything back, including that mark. The delivery is then retried about a second later, and after the fifth failed delivery it is set aside for an operator.

Step 6 means a line gets a new question only when every earlier question on it was withdrawn. Once the customer has approved or declined a weight, or let it expire, later excess reports for that line are ignored.

## Output

The [Commercial order](../aggregates/agg-003-commercial-order.md) holds a new proposal in the pending state of [Proposal lifecycle](../states/sm-001-proposal-lifecycle.md). [WeightProposalOpened](../events/ev-007-weightproposalopened.md) carries the order, line, version, customer and deadline.

The Sales part ends here and the proposal waits for the first of three things:

- the customer’s answer
- the deadline, applied by the deadline sweep
- a withdrawal by the picker

Publishing the fact prompts the customer’s orders page to read again, where the proposal appears with its price. While the proposal is pending, Sales accepts no pack for the line and will not confirm the order.

For example, a line requests 750 g. Without the advance permission a report of 750 g fails as `invalid_measurement` and a report of 751 g opens a proposal. With the permission the allowance is 787.5 g, so 787 g fails and 788 g opens a proposal. A proposal opened at 12:00:00.000 has a deadline of 12:10:00.000.

## Related concepts

- [CMD-007 · OpenWeightProposal](../commands/cmd-007-openweightproposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
