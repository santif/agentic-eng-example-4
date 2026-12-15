---
type: Workflow
title: "Claim Preparation"
description: "A picker claims open work that has no assignee."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "WF-012"
x-spec-owner: "Fulfillment"
---
# WF-012 · Claim Preparation

## Trigger and state

A picker chooses an available order. A [matching retry](../rules/br-009-idempotent-intent.md) returns the previous acknowledgment before checking the preparation again. Fulfillment uses the current preparation, its version and the picker’s identity.

## Process

1. Refuse a missing preparation as `not_found`. Check that it is open or awaiting correction and matches the requested version. Otherwise return `stale_task`.
2. If it already has an assignee, return `already_claimed`. This includes a new claim by the current assignee.
3. Assign the picker, preserve all item progress and advance the preparation version. Start inactivity at the decision time, paused if any item is waiting. Record `AssignmentChanged`.

Two pickers starting from the same version cannot both claim the order. The second new request sees a changed version. The picker who succeeded can now see item details.

## Related concepts

- [CMD-012 · ClaimPreparation](../commands/cmd-012-claimpreparation.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
