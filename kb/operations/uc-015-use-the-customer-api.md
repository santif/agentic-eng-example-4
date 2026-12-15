---
type: Use Case
title: "Use the customer API"
description: "Customer client · Use the customer API."
tags: [shared, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-015"
x-spec-owner: "Shared"
---
# UC-015 · Use the customer API

## Actor and inputs

Customer client. A current customer access token for the shop API. Mutations require JSON, a fresh idempotency key and the resource version.

## Successful path

Read a shopping snapshot or send set, refresh, place or answer. Reuse exactly the same operations and prices as the browser. Replay matching commands after a lost response.

## Refusal and ordering

Reject browser cookies alone, ID tokens, expired credentials and staff operations. A missing key is malformed. A conflicting key is a conflict.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [QRY-001 · GetShop](../queries/qry-001-getshop.md)
