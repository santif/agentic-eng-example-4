---
type: Reaction
title: "Sweep deadlines"
description: "The scheduler asks Sales to check up to 64 due decisions every second."
tags: [sales, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "R-007"
x-spec-owner: "Sales"
---
# R-007 · Sweep deadlines

## Trigger

The scheduler runs the sweep every second, with overlapping runs prevented for up to 10 seconds. After a restart, the first scheduled sweep takes up to 64 due proposals. Later sweeps continue the backlog. An operator can run the same check with `sales:expire-proposals`.

## Effect

Each sweep [lists up to 64 due proposals](../queries/qry-005-listdueproposals.md). A proposal is due when it is still pending and its deadline is at or before the database time. The oldest deadline comes first. For each proposal, Sales [runs the expiry check](../workflows/wf-006-expire-weight-proposal.md). It locks the order and reads the clock again, and records Expired with [WeightProposalResolved](../events/ev-008-weightproposalresolved.md) only if the proposal is still pending and due. The manual command repeats batches until a batch returns fewer than 64 proposals. `delivery:inspect` reports the age of the oldest overdue proposal.

## Races and missed runs

A customer answer, a withdrawal, the pilot observer and several runners may all reach the same proposal. Sales handles them one at a time on the order lock. The first to commit wins ([BR-004](../rules/br-004-first-resolution.md)), and the rest find the proposal resolved and change nothing. An answer at or after the deadline is also recorded as Expired, so the result does not depend on which one wins. A missed or failed sweep leaves the proposal pending and due, and the next sweep finds it.

## Related concepts

- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [QRY-005 · ListDueProposals](../queries/qry-005-listdueproposals.md)
- [R-006 · Observe consent](r-006-observe-consent.md)
