---
type: Architecture Decision Record
title: "Context-owned persistence"
description: "Local recovery needs transactionally consistent decisions, projections and event history."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "ADR-006"
x-spec-owner: "Shared"
---
# ADR-006 · Context-owned persistence

## Context

Local recovery needs transactionally consistent decisions, projections and event history.

## Decision

Use isolated schemas, credentials and migrations. Persist a JSONB state document per context and relational prices, measurements, due candidates and receipts. Serialize writers with a database lock.

## Alternative considered

An ORM would introduce framework types into the service boundary. Per-aggregate repositories would reduce contention at the cost of additional consistency protocols.

## Consequences and review trigger

The single row constrains throughput and document growth. Move to versioned aggregate rows before scaling history. Never grant cross-schema reads.

## Related concepts

- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md)
