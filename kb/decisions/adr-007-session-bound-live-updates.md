---
type: Architecture Decision Record
title: "Session-bound live updates"
description: "Revoked clients may keep a socket open. UI data may change after assignment loss."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "ADR-007"
x-spec-owner: "Shared"
---
# ADR-007 · Session-bound live updates

## Context

Revoked clients may keep a socket open. UI data may change after assignment loss.

## Decision

Use Laravel Broadcasting, local Reverb and Echo. Bind presence to one random login handle. A Node TLS proxy checks admission and ongoing access. Send only source and revision and reread authorized HTTP state.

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
