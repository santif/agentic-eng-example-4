---
type: State Machine
title: "Proposal lifecycle"
description: "A proposal can be resolved once for each measurement attempt."
tags: [sales, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "SM-001"
x-spec-owner: "Sales"
---
# SM-001 · Proposal lifecycle

## Transitions

| Starting point | Trigger | Result |
| --- | --- | --- |
| No proposal yet | Eligible excess weight reaches Sales | Pending, with its own deadline |
| No proposal yet | Valid withdrawal arrives first | Withdrawn before opening, with no weight or deadline |
| Pending | Customer approves or declines before the deadline | Approved or declined |
| Pending | Withdrawal wins before the deadline | Withdrawn |
| Pending | Due check, answer or withdrawal at or after the deadline | Expired |

Each result is final for that attempt. A duplicate measurement cannot reopen it. Sales refuses a new customer answer after resolution. A retry of an accepted request returns the original result. Only a successful withdrawal lets a different attempt lead to another proposal for that item.

## Related concepts

- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
