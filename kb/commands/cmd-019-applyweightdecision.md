---
type: Command
title: "ApplyWeightDecision"
description: "Sales reports the resolution and measurement identity."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-019"
x-spec-owner: "Fulfillment"
---
# CMD-019 · ApplyWeightDecision

## Intent and authority

Sales reports the resolution and measurement identity.

## Admission

Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
