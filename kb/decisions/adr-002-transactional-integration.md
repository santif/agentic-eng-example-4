---
type: Architecture Decision Record
title: "Transactional integration"
description: "Each area persists outgoing messages with the change and recognizes repeated deliveries."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "ADR-002"
x-spec-owner: "Shared"
---
# ADR-002 · Transactional integration

## Context

An accepted checkout must survive a worker crash or a broker outage. Sending an order twice must still create only one preparation.

## Decision

Commit the owning state, command result and outbox in one SQLx transaction. Use stable publication IDs and durable JetStream subscriptions. Record consumer effects and inbox before acknowledgment.

Use one integration contract. Events carry the shared units, terms, pack values and outcomes directly. Keep local facts and receiving commands private to their contexts. Validate payloads before running a workflow.

## Alternative considered

Publishing directly or dispatching a Laravel job after commit leaves a loss window. A distributed transaction couples availability.

## Consequences and review trigger

Changes to shared values can affect published fields. Check the event examples and both contexts together. Reconsider separate message types if a subscriber needs a different representation or an independent release cycle.

Consumers can lag behind the publisher and receive duplicates. A publication lease lasts five seconds. Each business consumer records delivery independently. Keep broker retention, quarantined failures and replay operationally visible.

## Related concepts

- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
