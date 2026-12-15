---
type: Architecture Decision Record
title: "Context-owned persistence"
description: "Each area keeps its own relational state, locks the affected records and saves outgoing facts with each change."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "ADR-006"
x-spec-owner: "Shared"
---
# ADR-006 · Context-owned persistence

## Context

Local recovery needs transactionally consistent decisions, projections and event history.

## Decision

Each context owns a PostgreSQL schema, role, migration and SQLx adapter. Map aggregate state to typed columns, including frozen terms, exact decimal quantities and amounts, measurement versions and lifecycle states. Use relational primary keys, local foreign keys and constraints. Separate reads compose a consistent snapshot with access predicates in SQL.

Lock the affected root before taking decision time. Checkout locks the customer's basket and reads all affected offers under shared locks in product order. Persist the new order, basket change, command acknowledgment and outgoing events together. Reactions commit the inbox key with their effects. Serialize concurrent requests for the same command key, including the first request. Store a SHA-256 digest of the normalized input and individual command acknowledgment fields.

Keep JSONB only for event envelopes on the outbox and failed delivery records. These retain the message needed for publication or replay. Unreadable deliveries retain their original bytes. The business tables are the authority for queries and decisions.

## Alternative considered

A context-wide document put unrelated writes behind the same lock and forced clients to reconstruct database constraints. An ORM would introduce framework types into the service boundary.

## Consequences and review trigger

Independent roots can make progress concurrently. A per-context publication counter briefly serializes the final outbox inserts in commit order. Measure contention there and the size of order histories before increasing traffic. Never grant cross-schema reads. This development example installs a clean schema and has no data conversion path.

## Related concepts

- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
