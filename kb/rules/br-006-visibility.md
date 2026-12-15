---
type: Business Rule
title: "Visibility"
description: "Access depends on the signed-in person, the action and the particular order or preparation."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "BR-006"
x-spec-owner: "Shared"
---
# BR-006 · Visibility

A person can open any workspace their roles permit. Each action checks its required role. Choosing a workspace does not grant that role. The customer API allows only customer actions. An order belongs to one account. Other customers cannot see it and receive the same answer as for a missing order when they try to decide a proposal.

The merchant workspace shows offers without customer orders. Pickers share queue summaries without customer identities. Only the assigned picker sees the items or can record work. Each browser login has its own live channel. Known revocation blocks the next protected access. Losing contact with the identity provider cannot keep old permissions valid indefinitely.

## Example

Two separate browser logins can belong to the same person. Ending one local login removes access for its tabs. A revocation for the whole account can affect both.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [C-013 · Principal](../concepts/c-013-principal.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [QRY-001 · GetShop](../queries/qry-001-getshop.md)
- [QRY-002 · ListOffers](../queries/qry-002-listoffers.md)
- [QRY-006 · ListPreparations](../queries/qry-006-listpreparations.md)
- [BR-010 · Login and credential lifetime](br-010-login-and-credential-lifetime.md)
- [BR-011 · Command admission](br-011-command-admission.md)
