---
type: Workflow
title: "Start Preparation"
description: "Create one open unassigned preparation."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-011"
x-spec-owner: "Fulfillment"
---
# WF-011 · Start Preparation

## Input

An accepted order supplies its identity and frozen commercial lines.

## Decision and ordering

Create one open unassigned preparation. A repeated placement preserves the existing assignment and every recorded pack.

## Output

Create the preparation at version zero with every line available. Emit `AssignmentChanged` once. If another envelope refers to the same order, return the existing preparation unchanged and emit nothing.

## Related concepts

- [CMD-011 · StartPreparation](../commands/cmd-011-startpreparation.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
- [VO-006 · Order identity](../values/vo-006-order-identity.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
