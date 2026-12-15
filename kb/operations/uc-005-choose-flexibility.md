---
type: Use Case
title: "Choose flexibility"
description: "Allow a limited increase on weighed products for one purchase."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-005"
x-spec-owner: "Sales"
---
# UC-005 · Choose flexibility

## Actor and inputs

The customer reviews a basket containing at least one product sold by weight.

## Successful path

Review the maximum amount beside each weighed item. Select the optional 5% allowance at checkout and place the order. One choice applies to each weighed item separately. The next purchase starts with the option off.

## Refusal and ordering

Leaving the choice off means any increase requires a proposal. Even with consent, a heavier pack beyond that item's limit requires a decision. The choice cannot increase a piece count or amend an order already placed.

## Related concepts

- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [UC-001 · Place order](uc-001-place-order.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
