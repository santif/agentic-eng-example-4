---
type: Workflow
title: "Withdraw Pack"
description: "Ask Sales to withdraw a pack while the picker waits for an answer."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "WF-017"
x-spec-owner: "Fulfillment"
---
# WF-017 · Withdraw Pack

## Trigger and state

The picker selects an item to withdraw. A [matching retry](../rules/br-009-idempotent-intent.md) returns the existing acknowledgment. For a new request Fulfillment identifies the current measurement.

## Process

1. Check existence (`not_found`), editable phase and version (`stale_task`), assignment (`not_assigned`) and product membership (`missing_line`).
2. Require an item awaiting an answer. Return `not_waiting` for any other state, including a withdrawal already in progress.
3. Mark the item as withdrawing. Keep the weight and measurement version fixed. Record `WithdrawalRequested` for that attempt.
4. Advance the preparation version and restart the activity interval with the clock paused. Record `AssignmentChanged`.

The picker waits for Sales. If approval won first, that exact pack remains approved. Only a confirmed withdrawal makes the item available for a replacement.

## Related concepts

- [CMD-017 · WithdrawPack](../commands/cmd-017-withdrawpack.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
