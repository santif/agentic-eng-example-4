---
type: Functional Requirement
title: "Protect customer and staff access"
description: "A signed-in person can act only within current authority."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-007"
x-spec-owner: "Shared"
---
# FR-007 · Protect customer and staff access

## Required behavior

A signed-in person can act only within current authority.

## Acceptance

Permit role switching for a multi-role login. Deny an unrelated order, assignment, workspace or channel. End access on logout. An unrelated login remains usable. Verify customer tokens separately.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
