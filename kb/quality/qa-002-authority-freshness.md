---
type: Quality Attribute
title: "Authority freshness"
description: "Deny known revocation immediately and close the affected socket within one second locally."
tags: [shared, quality]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T20:14:49Z" }
x-spec-id: "QA-002"
x-spec-owner: "Shared"
---
# QA-002 · Authority freshness

Deny known revocation immediately and close the affected socket within one second locally.

## Measurement

Bound web authority to sixty seconds from the latest successful issuer check, including queue delay. Test outage, unrelated login and role loss. Background refresh never extends idle access. Browser inactivity is thirty minutes with an eight-hour absolute bound. A separately issued API credential can live for at most 120 seconds without a matching signal.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
