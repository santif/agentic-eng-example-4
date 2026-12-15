---
type: Use Case
title: "Change assignment"
description: "Picker · Change assignment."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-009"
x-spec-owner: "Fulfillment"
---
# UC-009 · Change assignment

## Actor and inputs

Picker. Current task version. Release requires ownership. Takeover requires another assignee and 15 eligible idle minutes.

## Successful path

Release to the common queue or explicitly confirm a takeover. Change the assignment and advance the version. Preserve previous packing and pending work.

## Refusal and ordering

Reject stale_task before not_assigned on release or already_claimed on early takeover. No timer transfers control.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [CMD-013 · TakeOverPreparation](../commands/cmd-013-takeoverpreparation.md)
- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [CMD-014 · ReleasePreparation](../commands/cmd-014-releasepreparation.md)
- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [QRY-006 · ListPreparations](../queries/qry-006-listpreparations.md)
