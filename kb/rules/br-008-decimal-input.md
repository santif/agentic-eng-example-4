---
type: Business Rule
title: "Decimal input"
description: "Use mathematical value when accepting amounts."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "BR-008"
x-spec-owner: "Shared"
---
# BR-008 · Decimal input

Accept a JSON number or decimal text. Reject empty values, whitespace, nondecimal tokens, inputs longer than 40 bytes, exponents outside minus twelve through twelve and values outside zero through one million. Normalize before enforcing whole quantities or at most two significant fractional digits for prices. Rates must be positive. Never use binary floating point for money.

## Example

The texts 450, 450.0 and 0450.00 describe the same whole quantity. A half gram is invalid.

# Examples

Bounded decimal text supplied as a quantity.

| Input | Result |
| --- | --- |
| 450 | 450 |
| 450.0 | 450 |
| 0450.00 | 450 |
| 45e1 | 450 |
| 450.1 | reject |
| 1000000 | 1000000 |
| 1000001 | reject |
| -1 | reject |

## Related concepts

- [AC-006 · Canonical whole quantity](../computations/ac-006-canonical-whole-quantity.md)
- [ADR-005 · Exact units and consent](../decisions/adr-005-exact-units-and-consent.md)
- [BR-001 · Agreed terms](br-001-agreed-terms.md)
- [C-016 · Decimal quantity](../concepts/c-016-decimal-quantity.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [UC-007 · Set a basket quantity](../operations/uc-007-set-a-basket-quantity.md)
- [VO-001 · Money](../values/vo-001-money.md)
- [WF-002 · Set Basket Quantity](../workflows/wf-002-set-basket-quantity.md)
