---
type: Use Case
title: "Open or end a workspace"
description: "Account holder · Open or end a workspace."
tags: [shared, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "UC-012"
x-spec-owner: "Shared"
---
# UC-012 · Open or end a workspace

## Actor and inputs

Account holder. A browser follows the store sign-in redirect and completes issuer authentication.

## Successful path

Start a fresh server session. Select any authorized workspace. End the local login before redirecting to issuer logout. Invalidate related tabs and leave unrelated sessions active.

## Refusal and ordering

Reject mismatched state, nonce or claims. Deny unauthorized workspaces. An invalid logout callback cannot revoke an unrelated login.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-013 · Principal](../concepts/c-013-principal.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
