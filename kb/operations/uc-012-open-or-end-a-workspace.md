---
type: Use Case
title: "Open or end a workspace"
description: "Sign in, choose a permitted workspace and end a browser login."
tags: [shared, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "UC-012"
x-spec-owner: "Shared"
---
# UC-012 · Open or end a workspace

## Actor and inputs

A person follows the store's sign-in link and authenticates with the identity provider.

## Successful path

By default the store opens the first role the person holds in this order — customer, merchant, picker. A person with several roles can switch between them. Signing out ends local access for all tabs sharing the login before redirecting to the provider. Separate logins remain independent unless covered by a wider revocation.

## Refusal and ordering

An invalid sign-in response cannot establish a login. An unavailable role shows an access error and a way back. When a login ends, sign in again to resume. Invalid provider logout messages do not end other people's sessions.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-013 · Principal](../concepts/c-013-principal.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
- [R-011 · Apply provider logout](../reactions/r-011-apply-provider-logout.md)
