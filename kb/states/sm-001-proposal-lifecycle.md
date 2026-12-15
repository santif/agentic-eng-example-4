---
type: State Machine
title: "Proposal lifecycle"
description: "Pending becomes resolved exactly once."
tags: [sales, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "SM-001"
x-spec-owner: "Sales"
---
# SM-001 · Proposal lifecycle

## Transitions

Pending becomes resolved exactly once. Approval or decline before the deadline wins if first. Withdrawal releases that measurement. At equality or later expiry wins. A withdrawal received before opening enters WithdrawnBeforeOpening. It records a terminal version without inventing a measurement or a customer deadline. A later opening for that version has no effect.

## Related concepts

- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
