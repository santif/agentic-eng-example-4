---
type: Business Rule
title: "Decimal input"
description: "Quantities are whole units and prices must be exactly representable in cents."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:12:53Z" }
x-spec-id: "BR-008"
x-spec-owner: "Shared"
---
# BR-008 · Decimal input

The input reader accepts a number or decimal text. The decimal spelling must fit in 40 bytes. It can contain only ASCII digits, a decimal point, signs and an exponent marker (`e` or `E`). Whitespace is invalid. The exponent, when present, must be an integer from −12 through 12. After normalization the value must be from zero through 1,000,000. Quantities allow no fractional part and prices allow at most two fractional digits.

A product price must be positive. A quantity of zero removes a basket item or requests an omission in preparation. Keep decimal precision when comparing quantities and calculating amounts.

## Example

450, 450.0 and 0450.00 as text describe the same count. A half gram is invalid. A price of 4.500 is valid, while 4.501 is too precise.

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
