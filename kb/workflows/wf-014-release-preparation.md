---
type: Workflow
title: "Release Preparation"
description: "Check assignment and version."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-014"
x-spec-owner: "Fulfillment"
---
# WF-014 · Release Preparation

## Input

The current picker supplies a preparation and version.

## Decision and ordering

Check assignment and version. Remove the assignment while preserving settled lines and unresolved measurements for the next picker.

## Output

Leave the task unassigned at the next version and emit `AssignmentChanged`. An outstanding request still belongs to its original measurement version. Only the current picker may release the task.

## Related concepts

- [CMD-014 · ReleasePreparation](../commands/cmd-014-releasepreparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
