---
type: Functional Requirement
title: "Supply actual quantities"
description: "A picker can record a suitable pack or explain a shortage."
tags: [fulfillment, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-004"
x-spec-owner: "Fulfillment"
---
# FR-004 · Supply actual quantities

## Required behavior

A picker can record a suitable pack or explain a shortage.

## Acceptance

Accept fewer pieces and weighted packs within bounds. Reject unsuitable nonzero amounts. If no pack qualifies, record an omission. Freeze a heavier pack while other lines remain editable.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [UX-003 · Picking workspace](../design/ux-003-picking-workspace.md)
