---
type: Quality Attribute
title: "Authority freshness"
description: "Deny known revocations on the next protected request and close the affected live socket within one second locally."
tags: [shared, quality]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:03:27Z" }
x-spec-id: "QA-002"
x-spec-owner: "Shared"
---
# QA-002 · Authority freshness

## Target

Deny access on the next protected check after revocation. Close the affected socket within 1,000 ms on the local stack. Browser access requires an identity check less than 60 seconds old, including queue delays. Enforce the idle and absolute limits and the separate API lifetime in the login rule.

## Measurement procedure

Use two independent logins and a client that keeps its socket open. End one login. Time socket closure, try another protected read and confirm the unaffected login still works. Repeat with a provider revocation, checking which credentials it covers. For a role change or a stopped worker, measure from the last successful identity check.

Exercise idle and absolute expiry without waiting for the full lifetime by changing the disposable login fixture. Separately let a real API token expire. Check denial of wrong audiences, identity tokens and staff-only credentials. Report the longest observed delay for each condition and identify any simulated clock changes.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
- [R-011 · Apply provider logout](../reactions/r-011-apply-provider-logout.md)
