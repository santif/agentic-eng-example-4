---
type: Functional Requirement
title: "Protect customer and staff access"
description: "Every signed-in customer, merchandiser or picker can view and change only what their current roles and active session allow."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-007"
x-spec-owner: "Shared"
---
# FR-007 · Protect customer and staff access

## Required behavior

Customers and staff sign in to work with their own data and the tasks their roles allow.

## Acceptance

- Each person can switch among their permitted workspaces. A customer sees only their own orders. A picker sees item details only while assigned.
- A live connection belongs to one browser login. A different login cannot subscribe to it. Updates cause an authorized read of the current view.
- Signing out ends access in tabs sharing the login. The identity provider can revoke a session or older credentials for a whole account. A role change ends the affected login when detected.
- Expired or stale access requires a fresh identity check. An API credential has its own lifetime and authority.

## Example

Two browsers use separate logins for one account. Ending the first local login closes its live connection. The second can remain active unless a provider signal also covers it.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
