---
type: Command
title: "OpenWeightProposal"
description: "A reported excess identifies the order, line, version and grams."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-007"
x-spec-owner: "Sales"
---
# CMD-007 · OpenWeightProposal

## Intent and authority

A reported excess identifies the order, line, version and grams.

## Admission

Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
