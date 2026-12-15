---
type: Business Rule
title: "Login and credential lifetime"
description: "Browser and API access each require a current identity and end under different conditions."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "BR-010"
x-spec-owner: "Shared"
---
# BR-010 · Login and credential lifetime

## Browser login

The store uses a one-use sign-in challenge. The reply must match the challenge, include a code and arrive within five minutes, including the last instant. The store verifies the code exchange, issuer, identity proof, nonce, matching subject and browser client. It needs a recognized role and a refresh token. A successful replacement removes the previous login if it is still active in that browser.

The login expires after 30 minutes of inactivity or eight hours from sign-in. Opening an authorized workspace in the foreground or sending an authenticated browser command renews the idle period. Background refreshes, live hints and permission checks do not. Access also stops once the last successful identity check is 60 seconds old or a revocation applies. A change to the set of recognized roles, even an additional role, ends the login on reconciliation.

## Customer API

Each call needs a signed bearer access token for the configured issuer, the `shop-api` audience and the customer role. The authorized client is `shop-api-client` or `shop-test`. The latter is intended for local tests. The guard accepts that client name independently of build mode. Its lifetime from issue to expiry must be 1 through 120 seconds. The store checks the subject, provider session and revocation. Cookies and identity tokens cannot authorize the call.

## Example

A customer keeps a page open while background updates arrive for half an hour. Without a foreground visit or command, the login expires. A separate API credential can remain usable until its own expiry or revocation.

## Related concepts

- [BR-006 · Visibility](br-006-visibility.md)
- [C-013 · Principal](../concepts/c-013-principal.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [QRY-001 · GetShop](../queries/qry-001-getshop.md)
- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [R-011 · Apply provider logout](../reactions/r-011-apply-provider-logout.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [BR-011 · Command admission](br-011-command-admission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
