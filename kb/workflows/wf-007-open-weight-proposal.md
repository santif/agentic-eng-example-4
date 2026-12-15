---
type: Workflow
title: "Open Weight Proposal"
description: "Check the agreed limit and current version."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-007"
x-spec-owner: "Sales"
---
# WF-007 · Open Weight Proposal

## Input

A reported excess identifies the order, line, version and grams.

## Decision and ordering

Check the agreed limit and current version. Ignore a duplicate, a superseded measurement or a closed order. Open a ten-minute decision only for a genuine excess.

## Output

Store the measured quantity, version and deadline. `WeightProposalOpened` identifies the customer and the proposal to observe. A missing line or invalid excess is a processing failure. An obsolete measurement yields no fact and never restarts the clock.

## Related concepts

- [CMD-007 · OpenWeightProposal](../commands/cmd-007-openweightproposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
