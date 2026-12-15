---
type: Workflow
title: "Take Over Preparation"
description: "Require an assigned open preparation and at least fifteen active idle minutes."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-013"
x-spec-owner: "Fulfillment"
---
# WF-013 · Take Over Preparation

## Input

A different picker supplies the preparation and current version.

## Decision and ordering

Require an assigned open preparation and at least fifteen active idle minutes. Exclude intervals awaiting a decision. Transfer ownership and preserve packs.

## Output

Transfer the task to the new picker, restart its activity clock and publish `AssignmentChanged` at the next task version. A picker cannot take over their own task or one that is still protected by the activity window.

## Related concepts

- [CMD-013 · TakeOverPreparation](../commands/cmd-013-takeoverpreparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
