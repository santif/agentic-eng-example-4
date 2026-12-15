---
type: Value Object
title: "Money"
description: "A unit price is a positive amount in US dollars, exact to cents, up to $1,000,000."
tags: [shared, values]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "VO-001"
x-spec-owner: "Shared"
---
# VO-001 · Money

## Meaning and construction

A price is the rate per piece or per kilogram. Equivalent inputs such as 4.5 and 4.50 represent $4.50. A rate of 4.501 is invalid. The store keeps full precision when extending the rate to a quantity, then rounds the product amount to cents with half cents rounded up.

A valid positive rate can yield a zero line amount after rounding. For example, one gram at $4.50 per kilogram costs $0.0045 before rounding.

## Related concepts

- [C-001 · Offer](../concepts/c-001-offer.md)
- [C-005 · Estimate](../concepts/c-005-estimate.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
