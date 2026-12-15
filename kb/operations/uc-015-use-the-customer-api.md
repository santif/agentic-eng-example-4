---
type: Use Case
title: "Use the customer API"
description: "Read shopping information and issue customer actions through the API."
tags: [shared, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "UC-015"
x-spec-owner: "Shared"
---
# UC-015 · Use the customer API

## Actor and inputs

A customer application supplies a current bearer access token for the shop API. A change also needs a JSON body, a fresh idempotency key and the relevant basket or measurement version.

## Successful path

Read the market, basket and order history. Submit a quantity change, refresh the basket, place an order or answer a proposal. Keep the command acknowledgment and reread the shop for current results. After a lost response, replay exactly the same request with the same key.

## Refusal and ordering

Browser cookies or an identity token alone cannot authorize the API. Staff actions are forbidden. A missing key is malformed. Changing the input under a successful key causes a conflict. A customer cannot answer for another account.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [QRY-001 · GetShop](../queries/qry-001-getshop.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
