---
type: Query
title: "ListDueProposals"
description: "The deadline sweep reads up to 64 pending proposals at or beyond their deadline, earliest first."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:12:53Z" }
x-spec-id: "QRY-005"
x-spec-owner: "Sales"
---
# QRY-005 · ListDueProposals

## Scope and result

This is an internal query with no browser or API entry. Its readers are the scheduled deadline sweep of [Sweep deadlines](../reactions/r-007-sweep-deadlines.md), which runs every second, and the operator’s catch-up command. It takes no input.

The result is the identity of each proposal that is still pending and whose deadline is at or before the database clock when the query starts. Each identity is an order, a line and a measurement version. The query returns at most 64, ordered by deadline, then order reference, product reference and version, so the longest overdue come first. It returns no weight, deadline or customer.

When more than 64 proposals are due, the rest wait for the next read. The scheduled sweep reads again on its next tick. The catch-up command reads repeatedly until a batch has fewer than 64.

## Consistency

The query reads committed data without locking and changes nothing. Being on the list does not make a proposal expired. Between this read and the check, an answer or a withdrawal may settle the proposal. The reader therefore sends each identity to [Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md), which locks the order and decides again. Two sweeps running at once may read the same candidates, and only one of them records each expiry.

A proposal stays on the list until it has an outcome, so a missed tick or a failed pass loses nothing. When the check of one candidate fails, the pass stops, and the next read returns that candidate again.

## Related concepts

- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [QRY-007 · Inspect delivery](qry-007-inspect-delivery.md)
