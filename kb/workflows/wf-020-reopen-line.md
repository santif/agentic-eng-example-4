---
type: Workflow
title: "Reopen Line"
description: "Ignore unrelated revisions."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-020"
x-spec-owner: "Fulfillment"
---
# WF-020 · Reopen Line

## Input

Sales flags a product on a submitted revision.

## Decision and ordering

Ignore unrelated revisions. Archive the pack on the flagged line and reopen it for correction while leaving other lines settled.

## Output

Preserve the submission revision, advance the task version and emit `AssignmentChanged`. The assigned picker may correct the flagged line and submit a higher revision. A stale correction cannot reopen the task.

## Related concepts

- [CMD-020 · ReopenLine](../commands/cmd-020-reopenline.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
