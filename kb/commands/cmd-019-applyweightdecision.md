---
type: Command
title: "ApplyWeightDecision"
description: "A resolved Sales weight proposal delivers an approval, decline, expiry or withdrawal for one measurement attempt."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:08:40Z" }
x-spec-id: "CMD-019"
x-spec-owner: "Fulfillment"
---
# CMD-019 · ApplyWeightDecision

## Intent and authority

Fulfillment translates a weight decision from Sales into a request to apply that result. A picker cannot manufacture an approval.

## Target and inputs

Use the order, product and positive measurement version. The outcome is `Approved`, `Declined`, `Expired` or `Withdrawn`. The customer identifier travels with the published decision and stays out of the local command.

## Admission and retries

A repeated event has at most one effect. A missing preparation or product can cause delivery to fail. A decision for a superseded attempt leaves the current pack alone.

## Related concepts

- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
