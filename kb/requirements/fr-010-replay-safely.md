---
type: Functional Requirement
title: "Replay safely"
description: "An interrupted command or delivery has one business effect."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-010"
x-spec-owner: "Shared"
---
# FR-010 · Replay safely

## Required behavior

An interrupted command or delivery has one business effect.

## Acceptance

Lose a reply and retry with the original key. Interrupt publication before marking the outbox and interrupt consumption before acknowledgment. A second replica must recover without another preparation or charge.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
