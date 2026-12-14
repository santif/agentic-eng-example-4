---
type: Reaction
title: "Sweep deadlines"
description: "Triggered by A one-second tick, startup or manual catch-up."
tags: [sales, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "R-007"
x-spec-owner: "Sales"
---
# R-007 · Sweep deadlines

## Trigger

A one-second tick, startup or manual catch-up.

## Effect

Read at most 64 indexed due versions in deadline order. Each runs the same serialized expiry decision as a manual check.

## Delays and duplicates

Multiple runners may race. Recheck before writing. A missed tick leaves the candidate discoverable.

## Related concepts

- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
