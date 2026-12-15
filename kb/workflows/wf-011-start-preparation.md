---
type: Workflow
title: "Start Preparation"
description: "An accepted order creates one preparation for the picker queue."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:09:34Z" }
x-spec-id: "WF-011"
x-spec-owner: "Fulfillment"
---
# WF-011 · Start Preparation

## Trigger and state

Fulfillment receives the order reference and agreed product lines from Sales. It checks for an existing preparation for that order before starting work.

## Process

1. If the event has already been applied, stop. If another event names an order with a preparation, preserve that preparation and produce no new fact, even when it is closed.
2. Otherwise create an open preparation without a picker. Start the preparation version, submission revision and measurement versions at zero. Copy the agreed terms into available items with no previous attempts.
3. Set creation time and last activity to the decision time, with no wait. Record `AssignmentChanged`. The order can now be claimed from the queue.

## Related concepts

- [CMD-011 · StartPreparation](../commands/cmd-011-startpreparation.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
- [VO-006 · Order identity](../values/vo-006-order-identity.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
