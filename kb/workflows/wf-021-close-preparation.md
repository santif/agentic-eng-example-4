---
type: Workflow
title: "Close Preparation"
description: "Close preparation after Sales confirms the current submission."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:09:34Z" }
x-spec-id: "WF-021"
x-spec-owner: "Fulfillment"
---
# WF-021 · Close Preparation

## Trigger and state

Sales has confirmed a ready or unfulfilled order. Both outcomes identify the order and submission revision.

## Process

1. Fail delivery as `missing_order` if there is no preparation.
2. Ignore the reply unless the preparation is submitted at the named revision. A reopened or closed preparation stays as it is.
3. Mark the matching submission done, advance the preparation version and record `AssignmentChanged`. Keep the recorded items and assignment.

The order leaves the active queue. A reply for revision 1 arriving while revision 2 is submitted cannot end the work.

## Related concepts

- [CMD-021 · ClosePreparation](../commands/cmd-021-closepreparation.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
