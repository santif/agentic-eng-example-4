---
type: Functional Requirement
title: "Recover overdue decisions"
description: "An operator can restore delivery and overdue processing without changing commercial policy."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-012"
x-spec-owner: "Shared"
---
# FR-012 · Recover overdue decisions

## Required behavior

An operator can restore delivery and overdue processing without changing commercial policy.

## Acceptance

Stop scheduling across a deadline. A manual catch-up and competing scheduled checks must produce a single expiration. Inspect outstanding delivery and replay a specific failed subscription with the original identity.

## Related concepts

- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
