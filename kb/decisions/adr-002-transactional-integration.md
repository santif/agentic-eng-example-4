---
type: Architecture Decision Record
title: "Transactional integration"
description: "A successful checkout must survive worker, network and broker failure."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T01:50:48Z" }
x-spec-id: "ADR-002"
x-spec-owner: "Shared"
---
# ADR-002 · Transactional integration

## Context

A successful checkout must survive worker, network and broker failure.

## Decision

Commit the owning state, command result and outbox in one SQLx transaction. Use stable publication IDs and durable JetStream subscriptions. Record consumer effects and inbox before acknowledgment.

Use one integration contract. Events carry the shared units, terms, pack values and outcomes directly. Keep local facts and receiving commands private to their contexts. Validate payloads before running a workflow.

## Alternative considered

Publishing directly or dispatching a Laravel job after commit leaves a loss window. A distributed transaction couples availability.

## Consequences and review trigger

Changes to shared values can affect published fields. Check the event examples and both contexts together. Reconsider separate message types if a subscriber needs a different representation or an independent release cycle.

Accept temporary lag and duplicates. Lease claims expire and each business consumer deduplicates independently. Keep broker retention, quarantined failures and replay operationally visible.

## Related concepts

- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md)
