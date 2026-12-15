---
type: Architecture Decision Record
title: "Session-bound live updates"
description: "Each login receives private hints and retrieves current data through an authorized read."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:29Z" }
x-spec-id: "ADR-007"
x-spec-owner: "Shared"
---
# ADR-007 · Session-bound live updates

## Context

Revoked clients may keep a socket open. A picker can lose access to items while looking at them.

## Decision

Use Laravel Broadcasting, local Reverb and Echo. Bind presence to one random login handle. A Node TLS proxy checks the origin and asks `GET /live` for the authenticated login handle before upgrading. Only that login's channel is allowed. The proxy rechecks access through `GET /api/live-check` before forwarding broadcasts and on a 400 ms timer. This check needs the ingress credential and an active login. A failed check closes the connection.

Send only the source and a counter scoped to this login and source. Read current data over HTTP with fresh authorization.

## Alternative considered

Broadcasting whole orders risks stale authorization. Channel signing alone does not terminate an existing socket on a missed revocation.

## Consequences and review trigger

Pay for repeated access checks. Reverb is a single local process. Verify multi-node delivery and per-socket cost before deployment.

## Related concepts

- [ADR-003 · Delegated identity](adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [QA-001 · Live convergence](../quality/qa-001-live-convergence.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [R-011 · Apply provider logout](../reactions/r-011-apply-provider-logout.md)
