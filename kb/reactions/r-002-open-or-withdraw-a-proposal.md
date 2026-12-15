---
type: Reaction
title: "Open or withdraw a proposal"
description: "Triggered by ExcessWeightMeasured or WithdrawalRequested."
tags: [sales, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "R-002"
x-spec-owner: "Sales"
---
# R-002 · Open or withdraw a proposal

## Trigger

Published integration event IE-005 · ExcessWeightMeasured v1 or IE-006 · WithdrawalRequested v1.

## Effect

For an eligible excess open the exact version with a ten-minute deadline. A withdrawal settles that version. Retain an early withdrawal as a terminal record.

## Delays and duplicates

Ignore a repeated measurement and do not reopen a final order. A withdrawal received after the deadline expires the proposal.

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
