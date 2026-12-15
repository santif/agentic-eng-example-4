---
type: Reaction
title: "Apply provider logout"
description: "A verified sign-out signal can end access for one provider session or for older credentials of an account."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "R-011"
x-spec-owner: "Shared"
---
# R-011 · Apply provider logout

## Trigger

The identity provider posts a signed logout token to `/api/logout`. The store checks the issuer, browser audience, signature and time claims. It needs a nonempty token ID, a logout event, no nonce and either a provider session or a subject. It rejects a signal issued more than 180 seconds ago or more than five seconds in the future.

## Effect

A session ID takes priority and revokes that provider session. With just the subject, the store denies credentials for that account issued at or before the signal time. Each protected access checks the applicable markers. An existing socket loses access when the proxy next checks the login.

## Repetition and ordering

The store remembers a logout token ID for five minutes and acknowledges a repeat without applying it again. A new marker lasts eight hours. An older signal cannot move the account cutoff backwards. A malformed signal leaves access unchanged.

## Related concepts

- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [R-009 · Reconcile permission](r-009-reconcile-permission.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
