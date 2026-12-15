---
type: Workflow
title: "Claim Preparation"
description: "Require an open matching version."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-012"
x-spec-owner: "Fulfillment"
---
# WF-012 · Claim Preparation

## Input

Picker identifies an available preparation and expected version.

## Decision and ordering

Require an open matching version. Claim only if unassigned. Losing a race gives no authority over the preparation.

## Output

Set the picker, record the activity time, advance the task version and emit `AssignmentChanged`. A missing or stale task and a task that already has a picker cannot be claimed.

## Related concepts

- [CMD-012 · ClaimPreparation](../commands/cmd-012-claimpreparation.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
