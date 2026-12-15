---
type: Functional Requirement
title: "Assign preparation"
description: "Only one assigned picker at a time can view and update an order’s preparation."
tags: [fulfillment, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-003"
x-spec-owner: "Fulfillment"
---
# FR-003 · Assign preparation

## Required behavior

Pickers share a queue. One picker at a time is responsible for each preparation.

## Acceptance

- An order appears as unassigned when Fulfillment receives it. Before assignment a picker sees a summary without the items or customer identity.
- If two people claim the same preparation, only the first successful claim gives access. The assignee may also claim other available work.
- Release leaves completed items and waiting decisions in place. A different picker can take over eligible work after 15 minutes of counted inactivity. Time spent awaiting a decision or withdrawal does not count.
- Submitted work stays locked until Sales replies, even if the queue offers takeover. A former assignee loses the ability to change the preparation.

## Example

One picker records the avocado and releases the preparation. The next picker sees that the avocado is packed and can continue with the grapes.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [UX-003 · Picking workspace](../design/ux-003-picking-workspace.md)
