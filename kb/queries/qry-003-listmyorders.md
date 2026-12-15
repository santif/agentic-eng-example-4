---
type: Query
title: "ListMyOrders"
description: "Show the owner’s orders newest first, with current estimates, exact decisions and any confirmed total."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "QRY-003"
x-spec-owner: "Sales"
---
# QRY-003 · ListMyOrders

## Scope and result

Show the owner’s orders newest first, with current estimates, exact decisions and any confirmed total. Reading a late proposal never expires it.

## Consistency

The orders tab reads the authenticated customer’s orders alone. The full shop query includes the same projection in its snapshot. Hide withdrawals received before the proposal opened. Keep withdrawals of genuine offers in the history. Pending proposals and unchecked submissions remain visible without the query changing them. A live hint causes a fresh authorized read.

## Related concepts

- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [QRY-001 · GetShop](qry-001-getshop.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
