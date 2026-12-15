---
type: Workflow
title: "Withdraw Pack"
description: "Require a pending measurement."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-017"
x-spec-owner: "Fulfillment"
---
# WF-017 · Withdraw Pack

## Input

Assigned picker identifies the pending line on the current preparation version.

## Decision and ordering

Require a pending measurement. Mark it withdrawing and request withdrawal for that exact version. Wait for Sales to decide the race.

## Output

Keep the reserved weight in the withdrawing state and emit `WithdrawalRequested` and `AssignmentChanged`. The task version advances while the measurement version stays fixed. A second withdrawal is refused while waiting for Sales.

## Related concepts

- [CMD-017 · WithdrawPack](../commands/cmd-017-withdrawpack.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
