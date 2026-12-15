---
type: Workflow
title: "Apply Weight Decision"
description: "Require a waiting line at the matching version."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-019"
x-spec-owner: "Fulfillment"
---
# WF-019 · Apply Weight Decision

## Input

Sales reports the resolution and measurement identity.

## Decision and ordering

Require a waiting line at the matching version. Reserve the approved pack, release on withdrawal or settle an omission. Resume the lease clock only when all waits end.

## Output

Approval reserves the exact weight. Withdrawal releases the line. Decline and expiry settle a zero pack and emit `LineChanged`. Each applied decision advances the task version and emits `AssignmentChanged`. A stale version or an already processed answer emits nothing.

## Related concepts

- [CMD-019 · ApplyWeightDecision](../commands/cmd-019-applyweightdecision.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
