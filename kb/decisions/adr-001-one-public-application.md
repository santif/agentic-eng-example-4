---
type: Architecture Decision Record
title: "One public application"
description: "Three roles share identity and terminology. The customer API must agree with web checkout."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "ADR-001"
x-spec-owner: "Shared"
---
# ADR-001 · One public application

## Context

Three roles share identity and terminology. The customer API must agree with web checkout.

## Decision

Build one Laravel Rust application with server-rendered workspaces, a customer JSON API and typed in-process calls to both contexts. Launch independent roles from one executable.

## Alternative considered

A separate BFF and network service per role would isolate deployment at the cost of additional network contracts, repeated guards and more releases.

## Consequences and review trigger

Scale HTTP and delivery separately. Web and delivery share a trust boundary for both credentials. Revisit service separation when independent ownership or stronger isolation becomes necessary.

## Related concepts

- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md)
