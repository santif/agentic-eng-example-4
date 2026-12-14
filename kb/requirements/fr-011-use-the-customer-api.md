---
type: Functional Requirement
title: "Use the customer API"
description: "A customer application can read and change its own shopping state."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-011"
x-spec-owner: "Shared"
---
# FR-011 · Use the customer API

## Required behavior

A customer application can read and change its own shopping state.

## Acceptance

Read offers, basket revision and orders. Submit the same normalized basket and consent operations as the web customer. Refuse missing credentials, staff mutations, ambiguous retries and another customer's order.

## Related concepts

- [ADR-001 · One public application](../decisions/adr-001-one-public-application.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
