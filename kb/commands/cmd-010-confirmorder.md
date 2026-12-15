---
type: Command
title: "ConfirmOrder"
description: "A submitted preparation carries the complete pack and revision."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-010"
x-spec-owner: "Sales"
---
# CMD-010 · ConfirmOrder

## Intent and authority

A submitted preparation carries the complete pack and revision.

## Admission

Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
