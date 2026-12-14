---
type: Functional Requirement
title: "Place a pickup order"
description: "A customer converts a reviewed basket into a commercial order."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-002"
x-spec-owner: "Sales"
---
# FR-002 · Place a pickup order

## Required behavior

A customer converts a reviewed basket into a commercial order.

## Acceptance

Search only published products. Change exact quantities and inspect the estimate. If an offer changes, retain the basket, show the difference and block placement. Restore an identical offer and allow placement. A retry returns the same order.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [UX-001 · Mobile market](../design/ux-001-mobile-market.md)
