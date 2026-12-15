---
type: Workflow
title: "Submit Preparation"
description: "Require each line to be settled."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-018"
x-spec-owner: "Fulfillment"
---
# WF-018 · Submit Preparation

## Input

Assigned picker supplies the current preparation version.

## Decision and ordering

Require each line to be settled. Increment the submission revision and freeze the complete pack snapshot until Sales replies.

## Output

Move the preparation to submitted and emit `PickingSubmitted` with every line and the new submission revision, followed by `AssignmentChanged`. A missing pack, including an approved weight awaiting recording, leaves the task editable.

## Related concepts

- [CMD-018 · SubmitPreparation](../commands/cmd-018-submitpreparation.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
