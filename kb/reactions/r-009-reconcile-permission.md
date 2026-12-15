---
type: Reaction
title: "Reconcile permission"
description: "Every ten seconds the scheduler looks for logins due for a permission check."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:17Z" }
x-spec-id: "R-009"
x-spec-owner: "Shared"
---
# R-009 · Reconcile permission

## Trigger

A scheduled scan of the logins in the live-session list runs every ten seconds. Overlapping scans are prevented for up to 25 seconds. `sessions:reconcile` runs the same scan on demand.

## Effect

In the default `RECONCILE=queued` mode, the scan queues a check for each active login whose last successful check is at least 15 and less than 60 seconds old. The job carries only the opaque session handle. It is tried up to 3 times, with backoffs of 2 and 5 seconds and a 12-second timeout. A login that is already 60 seconds stale is not queued, so an issuer outage does not pile up jobs. `RECONCILE=inline` runs the checks directly instead.

A check does nothing if the login was checked less than 15 seconds ago. The login is removed in any of these cases:

- It was revoked by a back-channel logout.
- It is 8 hours old or older.
- The issuer returns 400 or 401, or the refreshed identity has no usable account or recognized role.
- The refreshed token names a different subject, session, client or set of roles.

Otherwise the check stores the new check time and any rotated refresh token. It does so only if the stored login is unchanged since the check began, and it keeps the login's expiry.

## Delays and failures

A delayed or repeated job cannot bring back a login that was logged out or replaced, because the check stops when the record is missing or has changed. An unreadable refresh credential or unreachable issuer causes a check error. In queued mode a job can retry. In inline mode an error stops the current pass, so later logins can miss their check. Once 60 seconds have passed since the last successful check, the login no longer counts as active ([QA-002](../quality/qa-002-authority-freshness.md)). It gets no live hints and cannot open protected pages. The queued scan skips stale logins. An already queued check or a later inline check can restore access while the login record still exists. Otherwise the person must sign in again.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
- [R-011 · Apply provider logout](r-011-apply-provider-logout.md)
