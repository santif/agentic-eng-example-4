---
type: Functional Requirement
title: "Authorize limited excess"
description: "A customer can opt in at checkout to allow up to five percent extra weight on each weighed item for that order only."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-008"
x-spec-owner: "Sales"
---
# FR-008 · Authorize limited excess

## Required behavior

A customer can authorize up to 5% extra on each weighed item in one order. Without that choice, any weight over the request needs a separate answer.

## Acceptance

- The option starts unchecked. A customer sees the highest authorized amount for each weighed item before choosing. A later order starts with its own choice.
- The allowance applies separately to each weighed item, never to pieces. The highest covered weight is the greatest whole gram within the limit and the system's quantity range.
- A pack beyond the allowance still requires an answer. Withdrawing that proposal preserves the original allowance.

## Example

At $4.50 per kg, a 750 g request with permission covers 787 g for $3.54. At 788 g the store asks the customer.

## Related concepts

- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [UC-005 · Choose flexibility](../operations/uc-005-choose-flexibility.md)
- [UX-001 · Mobile market](../design/ux-001-mobile-market.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
