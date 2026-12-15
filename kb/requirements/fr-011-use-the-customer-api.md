---
type: Functional Requirement
title: "Use the customer API"
description: "An external customer application can read and update its own shopping state under the same commercial rules as the web market."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-011"
x-spec-owner: "Shared"
---
# FR-011 · Use the customer API

## Required behavior

A customer application can read the market, basket and order history, update the basket, refresh terms, place an order and answer a weight question.

## Acceptance

- The application must present a current customer access token. A browser login alone does not authorize the API. Merchant and picker actions are unavailable.
- A change needs a JSON request, an idempotency key and the relevant version. The same business rules apply to browser and API customers.
- The acknowledgment identifies the accepted action. A separate read returns current data. Another customer's order is inaccessible.

## Example

An app places an order but loses the response. It retries with the same key and inputs, receives the original order number and reads the order from the customer account.

## Related concepts

- [ADR-001 · One public application](../decisions/adr-001-one-public-application.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
