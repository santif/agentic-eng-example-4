---
type: Functional Requirement
title: "Authorize limited excess"
description: "A customer can explicitly allow up to five percent extra per weighed item."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T20:18:04Z" }
x-spec-id: "FR-008"
x-spec-owner: "Sales"
---
# FR-008 · Authorize limited excess

## Required behavior

A customer can explicitly allow up to five percent extra per weighed item.

## Acceptance

Leave the preference off initially. Display the maximum charge per eligible line. Store the choice with the order. Above the exact limit ask about that specific pack. Never extend the permission to pieces.

## Related concepts

- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [UC-005 · Choose flexibility](../operations/uc-005-choose-flexibility.md)
- [UX-001 · Mobile market](../design/ux-001-mobile-market.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
