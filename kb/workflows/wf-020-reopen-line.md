---
type: Workflow
title: "Reopen Line"
description: "Reopen the first item flagged for correction on the current submission."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:09:34Z" }
x-spec-id: "WF-020"
x-spec-owner: "Fulfillment"
---
# WF-020 · Reopen Line

## Trigger and state

Sales names a submitted revision and a product requiring correction.

## Process

1. Fail delivery as `missing_order` if the preparation is absent.
2. Ignore the request unless the preparation is submitted at the named revision. This check comes before looking up the item.
3. Fail as `missing_line` if the item is missing. Otherwise keep its prior packed result in the replacement history. Set just that item to available and flag it for correction.
4. Keep the assignee, measurement version, submission revision and previous activity time. Advance the preparation version and record `AssignmentChanged`.

The picker can record a new attempt. A reply about the previous revision cannot close the next submission.

## Related concepts

- [CMD-020 · ReopenLine](../commands/cmd-020-reopenline.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
