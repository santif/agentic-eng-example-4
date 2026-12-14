---
type: Functional Requirement
title: "Assign preparation"
description: "One authorized picker at a time can edit an order."
tags: [fulfillment, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-003"
x-spec-owner: "Fulfillment"
---
# FR-003 · Assign preparation

## Required behavior

One authorized picker at a time can edit an order.

## Acceptance

Race two claims against one version. Only the winner sees line details. Release and reclaim without losing a packed item. Confirm an idle takeover and reject the former assignee. Waiting time must not count.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [UX-003 · Picking workspace](../design/ux-003-picking-workspace.md)
