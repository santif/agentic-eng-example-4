---
type: Reaction
title: "Open or withdraw a proposal"
description: "Sales opens a ten-minute weight proposal for an excess pack, or settles it when the picker withdraws."
tags: [sales, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:29Z" }
x-spec-id: "R-002"
x-spec-owner: "Sales"
---
# R-002 · Open or withdraw a proposal

## Trigger

The Sales subscription receives [ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md) or [WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md) on `shop.fulfillment`.

## Effect of a measurement

Sales [checks the measurement](../workflows/wf-007-open-weight-proposal.md) against the order. The line must exist and be a kg line. The version must be at least 1. The weight must be whole grams, no more than 1,000,000, and above the allowance in [BR-003](../rules/br-003-pack-suitability.md) and [BR-007](../rules/br-007-advance-consent.md). Sales refuses the measurement otherwise.

A valid new measurement opens a pending proposal unless superseded or blocked by another attempt. Its deadline is ten minutes after Sales handles the message, by the Sales clock. Sales records [WeightProposalOpened](../events/ev-007-weightproposalopened.md).

## Effect of a withdrawal

The line must exist and be a kg line, and the version must be at least 1. Sales then [settles the version](../workflows/wf-008-withdraw-proposal.md) with the [first resolution](../rules/br-004-first-resolution.md) rule:

- **Proposal pending:** Withdrawn before the deadline, Expired at or after it. Sales records [WeightProposalResolved](../events/ev-008-weightproposalresolved.md).
- **No proposal yet for this version:** Sales stores a final withdrawal without a weight or deadline and records WeightProposalResolved with `Withdrawn`.
- **Already resolved:** nothing changes. Fulfillment already has, or will receive, the earlier result.

## Repeated, late and out-of-order messages

Sales ignores a measurement without opening a new proposal in the following cases. The subscriber still remembers the applied event ID.

- The order is already final.
- That version is already known, including a withdrawal that arrived first, or Sales knows a later proposal for the line.
- Sales has accepted a pack of that version or later for the line.
- An earlier proposal for the line is still pending or ended in approval, decline or expiry. A new measurement cannot get around a decision that is already final.

A refusal is treated as a [delivery failure](r-010-deliver-a-published-fact.md). The message is tried up to five times about one second apart. Then it is parked for an operator to inspect and replay with `delivery:retry`.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [IE-007 · WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [CMD-007 · OpenWeightProposal](../commands/cmd-007-openweightproposal.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [CMD-008 · WithdrawProposal](../commands/cmd-008-withdrawproposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [R-010 · Deliver a published fact](r-010-deliver-a-published-fact.md)
