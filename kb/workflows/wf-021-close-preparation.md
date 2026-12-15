---
type: Workflow
title: "Close Preparation"
description: "Close the matching submitted revision."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-021"
x-spec-owner: "Fulfillment"
---
# WF-021 · Close Preparation

## Input

Sales confirms pickup or an unfulfilled order for a revision.

## Decision and ordering

Close the matching submitted revision. Ignore late confirmations after correction or closure. Remove closed work from the active queue.

## Output

Mark the preparation done and publish `AssignmentChanged` once. Preserve its packs and revision for history. A final result for another revision leaves the active task unchanged.

## Related concepts

- [CMD-021 · ClosePreparation](../commands/cmd-021-closepreparation.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
