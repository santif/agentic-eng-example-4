---
type: Domain Event
title: "WeightProposalOpened"
description: "Sales opened a weight proposal that the order's customer can answer for ten minutes."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-007"
x-spec-owner: "Sales"
---
# EV-007 · WeightProposalOpened

## What happened

Sales accepted an excess measurement for an order that is not yet final and opened a pending [weight proposal](../concepts/c-006-weight-proposal.md) for that line and measurement version. Sales records the weight and a deadline. The deadline is exactly ten minutes (600,000 ms) after Sales handled the measurement, by the Sales database clock. It is not measured from the moment the picker weighed the pack, so a delivery delay does not shorten the customer's time.

Sales opens a proposal only for a new measurement version. It records nothing if:

- that version is already known, including a withdrawal that arrived first
- Sales has already accepted a pack of that version or later for the line
- any earlier proposal for the line is still pending or ended in anything other than a withdrawal

## What it means in Sales

Until the deadline, the customer who owns the order can approve or decline this exact weight. Their order view shows the proposed amount for the line, the difference from the requested amount, and the order total with and without this pack.

## Published form

Sales publishes this fact as [WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md). When the pilot observer is enabled, it [watches the proposal](../reactions/r-006-observe-consent.md) until the original deadline.

## Related concepts

- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-007 · WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [EV-008 · WeightProposalResolved](ev-008-weightproposalresolved.md)
