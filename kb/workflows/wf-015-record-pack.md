---
type: Workflow
title: "Record Pack"
description: "Check assignment and open line."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-015"
x-spec-owner: "Fulfillment"
---
# WF-015 · Record Pack

## Input

Assigned picker supplies preparation, version, line and positive quantity.

## Decision and ordering

Check assignment, line existence and line state before testing the positive quantity bounds. A settled, waiting or differently approved pack retains its specific refusal. Reject undersized weights and excess pieces. Freeze an excessive weight for consent or settle the line. After approval require exactly the reserved pack.

## Output

An acceptable pack settles the line and emits `LineChanged`. An excess needing consent freezes the weight and emits `ExcessWeightMeasured` instead. Both paths advance the task version and emit `AssignmentChanged`. A different positive weight cannot replace an approved pack.

## Related concepts

- [CMD-015 · RecordPack](../commands/cmd-015-recordpack.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
- [VO-003 · Piece count](../values/vo-003-piece-count.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
