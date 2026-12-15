---
type: Value Object
title: "Money"
description: "A unit price must be positive, at most 1,000,000 USD and exactly representable at two fractional digits."
tags: [shared, values]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "VO-001"
x-spec-owner: "Shared"
---
# VO-001 · Money

## Meaning and construction

A unit price must be positive, at most 1,000,000 USD and exactly representable at two fractional digits. Calculations preserve decimal precision until the line is rounded half up.

## Related concepts

- [C-001 · Offer](../concepts/c-001-offer.md)
- [C-005 · Estimate](../concepts/c-005-estimate.md)
- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
