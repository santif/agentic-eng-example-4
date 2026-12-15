---
type: Architecture Decision Record
title: "Exact units and consent"
description: "Exact decimal comparisons preserve weight limits and each line rounds half up to cents."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:57:01Z" }
x-spec-id: "ADR-005"
x-spec-owner: "Shared"
---
# ADR-005 · Exact units and consent

## Context

A pack can differ from the request and produce a half-cent tie.

## Decision

Use BigDecimal for terms, exact threshold comparisons and half-up rounding per line. Store NUMERIC projections. For weighed items use a 90 percent floor. Allow five percent extra only when chosen at checkout. Above the authorized weight, give the customer ten minutes to decide.

## Alternative considered

Binary floats can change threshold results. Fixed cents need extra intermediate precision for kilogram rates. A blanket allowance would remove customer choice.

## Consequences and review trigger

Bound input length and exponent. Include normalization in retries. Revisit monetary policy before adding currencies or taxes.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [C-016 · Decimal quantity](../concepts/c-016-decimal-quantity.md)
