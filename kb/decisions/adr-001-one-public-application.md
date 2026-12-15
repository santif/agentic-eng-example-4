---
type: Architecture Decision Record
title: "One public application"
description: "One application serves three workspaces and a customer API through the same business operations."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "ADR-001"
x-spec-owner: "Shared"
---
# ADR-001 · One public application

## Context

Customers can place orders in a browser or through an API. Staff use the same identity system but need different access to offers and preparation details.

## Decision

Build one Laravel Rust application with server-rendered workspaces, a customer JSON API and typed in-process calls to both contexts. Launch independent process roles from one executable. The public `GET /health` route answers `ok` without consulting the store services. It confirms that the application responds. Database, broker and subscriber health need separate checks.

## Alternative considered

A separate backend and network service per role would isolate deployment at the cost of additional network contracts, repeated guards and more releases.

## Consequences and review trigger

HTTP and delivery run as separate processes. Both can use both areas' credentials. Revisit service separation when independent ownership or stronger isolation becomes necessary.

## Related concepts

- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [QRY-007 · Inspect delivery](../queries/qry-007-inspect-delivery.md)
