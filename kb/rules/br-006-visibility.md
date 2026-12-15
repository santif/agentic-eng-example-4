---
type: Business Rule
title: "Visibility"
description: "The surface, role, session and resource must all permit access."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "BR-006"
x-spec-owner: "Shared"
---
# BR-006 · Visibility

Deny unauthenticated reads first. Verify workspace and command role, then ownership or current assignment. Conceal another customer’s order as absent. Show only queue summaries to other pickers. Authorize one channel per login. A matching revocation denies new protected access immediately. A missed change cannot extend permission past the freshness budget.

## Example

A second login for the same person owns a distinct handle. Revoking only the first leaves the second active.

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
