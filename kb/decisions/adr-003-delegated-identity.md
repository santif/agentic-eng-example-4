---
type: Architecture Decision Record
title: "Delegated identity"
description: "Customers and staff need one login, optional multiple roles and independent client credentials."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "ADR-003"
x-spec-owner: "Shared"
---
# ADR-003 · Delegated identity

## Context

Customers and staff need one login, optional multiple roles and independent client credentials.

## Decision

Use local Keycloak, authorization code with PKCE, a confidential browser client and a separate API audience. Laravel owns the Redis session, CSRF and request guards. Check resource authority in the application.

## Alternative considered

Local passwords would require password lifecycle management. A browser token alone would move revocation and token protection into the frontend.

## Consequences and review trigger

The issuer becomes an availability dependency. Refresh identity through jobs and deny stale authority. Keep test grants and development certificates out of deployment.

## Related concepts

- [ADR-007 · Session-bound live updates](adr-007-session-bound-live-updates.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-013 · Principal](../concepts/c-013-principal.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
