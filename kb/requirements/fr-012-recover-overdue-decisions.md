---
type: Functional Requirement
title: "Recover overdue decisions"
description: "An operator can inspect delivery health, drain overdue decisions and replay quarantined messages without changing commercial rules."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "FR-012"
x-spec-owner: "Shared"
---
# FR-012 · Recover overdue decisions

## Required behavior

An operator can find overdue decisions and failed deliveries, resume interrupted work and check the outcome.

## Acceptance

- An interruption cannot extend the time allowed to answer. Scheduled checks resume with the oldest due decisions. An operator can run a catch-up pass.
- Operators can distinguish pending publications, rejected messages and repeated delivery failures. After the cause is addressed they can retry one delivery for one recipient.
- A successful retry removes the stored failure and records the intervention. A failed retry leaves it available. The optional observer can recover its own work without deciding the commercial result.

## Example

A customer leaves an 810 g proposal unanswered during a scheduler outage. Two recovery passes find it overdue. Sales expires it once and Fulfillment omits the grapes when the result arrives.

## Related concepts

- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [QRY-007 · Inspect delivery](../queries/qry-007-inspect-delivery.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
