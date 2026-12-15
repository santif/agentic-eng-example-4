---
type: Workflow
title: "Release Preparation"
description: "The assigned picker releases work without losing progress or outstanding decisions."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "WF-014"
x-spec-owner: "Fulfillment"
---
# WF-014 · Release Preparation

## Trigger and state

The assigned picker requests release for a particular preparation version. A [matching retry](../rules/br-009-idempotent-intent.md) returns the previous acknowledgment even after reassignment.

## Process

1. Refuse missing work as `not_found`. Refuse a changed version, submitted phase or closed phase as `stale_task`.
2. Refuse anyone other than the assignee as `not_assigned`. This includes a new release of already unassigned work.
3. Clear the assignee. Keep the current phase, submission revision and all item states. Advance the preparation version and reset the activity time. An outstanding wait keeps the clock paused. Record `AssignmentChanged`.

The queue offers the preparation for another claim. A weight decision received before the next claim can still update the waiting item.

## Related concepts

- [CMD-014 · ReleasePreparation](../commands/cmd-014-releasepreparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
