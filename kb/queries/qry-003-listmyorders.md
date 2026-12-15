---
type: Query
title: "ListMyOrders"
description: "A customer reads their own orders newest first, with status, estimate, weight proposals and any confirmed total."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "QRY-003"
x-spec-owner: "Sales"
---
# QRY-003 · ListMyOrders

## Scope and result

A signed-in customer reads their own orders. Sales takes the customer from the sign-in, so no other customer’s order can appear. The orders page in the browser uses this query directly, and [GetShop](qry-001-getshop.md) includes the same list for the market page and the customer API.

Orders are listed newest first by the time they were placed. Orders placed in the same millisecond follow their reference. Each order has:

- its reference and placement time
- a status, explained below
- the confirmed total, present only once the order is final
- the current estimate
- its lines in product reference order
- its proposal history

**Status.** `Preparing` until Sales checks a submission. `Delayed · checking packed items` after Sales has sent a submission back for correction and no final result exists yet. `Ready for pickup` or `Unfulfilled` once the order is final. An order is unfulfilled when every line was omitted.

**Lines.** Each line shows the terms frozen at checkout, including the advance permission, the pack or omission reported so far, the line’s current amount and its maximum charge. The amount follows the most certain fact available:

1. the reported pack, when there is one
2. otherwise the latest proposal on the line: the proposed weight if it was approved, nothing if it was declined or expired
3. otherwise the requested quantity

The estimate is the sum of these amounts, and [Settlement](../rules/br-005-settlement.md) defines the final total. A line with a proposal also shows the choice in money: the price of the proposed weight, its difference from the requested quantity, the order estimate if the line is left out and the order estimate if the proposal is accepted.

**Proposal history.** Every proposal the customer was asked about, with its line, measurement version, weight, deadline and outcome. The outcome is blank while the proposal is pending and otherwise `Approved`, `Declined`, `Expired` or `Withdrawn`. A withdrawal that reached Sales before its measurement never became a question, as [Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md) describes, and stays out of this list. A proposal that was opened and then withdrawn stays in it.

For example, 750 g of grapes at $4.50 per kilogram shows an estimate of $3.38. After a proposal for 810 g is approved the estimate is $3.65. After it is declined or expires the estimate is $0.00 until a new pack is reported.

## Consistency

The orders, lines, packs and proposals come from one read-only snapshot of committed data. The query changes nothing. In particular it never settles a proposal: one whose deadline has passed keeps a blank outcome until [Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md) or processing a withdrawal or expiry records the result, following [Proposal lifecycle](../states/sm-001-proposal-lifecycle.md).

The list can be out of date as soon as it is returned. The page reads it again when the system signals a change to the customer’s orders.

## Related concepts

- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [QRY-001 · GetShop](qry-001-getshop.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
