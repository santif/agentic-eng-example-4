---
type: Workflow
title: "Submit Preparation"
description: "Submit every item for confirmation and lock the work until Sales replies."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "WF-018"
x-spec-owner: "Fulfillment"
---
# WF-018 · Submit Preparation

## Trigger and state

The assigned picker chooses Finish picking. On a [matching retry](../rules/br-009-idempotent-intent.md), Fulfillment returns the existing acknowledgment without submitting again. For a new request it takes the current items from the preparation.

## Process

1. Refuse missing work as `not_found`, a changed version or a phase other than open or correction as `stale_task`, and a caller without the assignment as `not_assigned`.
2. Collect every packed or omitted item. An available item, active wait or approved weight still needing recording returns `unfinished`. No revision is spent on a refusal.
3. Move the preparation to submitted. Keep the picker, increase the submission revision and record `PickingSubmitted` with every item's quantity, measurement version and reason.
4. Increase the preparation version, reset inactivity and record `AssignmentChanged`.

The first submission is revision 1. Edits, releases and takeovers are blocked until Sales requests correction or confirms the result. After correction the picker submits the entire preparation as revision 2.

## Related concepts

- [CMD-018 · SubmitPreparation](../commands/cmd-018-submitpreparation.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
