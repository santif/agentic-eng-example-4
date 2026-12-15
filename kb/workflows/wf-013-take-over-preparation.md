---
type: Workflow
title: "Take Over Preparation"
description: "Another picker can take over editable work after fifteen minutes of counted inactivity."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "WF-013"
x-spec-owner: "Fulfillment"
---
# WF-013 · Take Over Preparation

## Trigger and state

A different picker chooses takeover from the queue. An [accepted request replay](../rules/br-009-idempotent-intent.md) returns the previous acknowledgment before checking eligibility. The clock alone never transfers work.

## Process

1. Refuse a missing preparation as `not_found`. Check that the version matches and the phase is open or awaiting correction. Otherwise return `stale_task`, even when the queue shows a takeover option for a submitted order.
2. Require a current assignee other than the caller, no active wait and at least 900,000 ms of counted inactivity. If any condition fails, return `already_claimed`. An unassigned preparation needs a claim.
3. Replace the assignee, preserve the items, phase and submission revision and advance the preparation version. Restart inactivity and record `AssignmentChanged`.

At 899,999 ms takeover fails. One counted millisecond later it can succeed. The previous picker loses access to item details and cannot make new edits.

## Related concepts

- [CMD-013 · TakeOverPreparation](../commands/cmd-013-takeoverpreparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
