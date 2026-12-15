---
type: Use Case
title: "Change assignment"
description: "Release work for another picker or take over an inactive preparation."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:57:01Z" }
x-spec-id: "UC-009"
x-spec-owner: "Fulfillment"
---
# UC-009 · Change assignment

## Actor and inputs

The assigned picker can release the work. A different picker can request takeover after at least 15 minutes of eligible inactivity. Both use the current view.

## Successful path

Release makes the work available to claim. Confirming an eligible takeover transfers it directly. The new picker sees the completed items and pending decisions. Time spent waiting for a customer decision does not count toward inactivity.

## Refusal and ordering

No timer automatically reassigns work. The queue can still offer takeover after fifteen idle minutes on a submitted task. Confirming it fails because the work is locked until Sales replies. A closed or changed task cannot be transferred either. Only the assignee can release it. An early takeover, or takeover by the existing assignee, is refused.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [CMD-013 · TakeOverPreparation](../commands/cmd-013-takeoverpreparation.md)
- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [CMD-014 · ReleasePreparation](../commands/cmd-014-releasepreparation.md)
- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [QRY-006 · ListPreparations](../queries/qry-006-listpreparations.md)
