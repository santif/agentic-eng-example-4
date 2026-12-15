---
type: Workflow
title: "Edit Offer"
description: "Check the name and price."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-001"
x-spec-owner: "Sales"
---
# WF-001 · Edit Offer

## Input

Merchant supplies an offer reference, version, name, unit, price and visibility.

## Decision and ordering

Check the name and price. Use a new identity only for creation. Reject a stale version before replacing the terms and retaining the previous price.

## Output

The offer gets the next version and emits `OfferChanged` with its identity and visibility. A new offer has no previous price. An edit keeps the image and records the old price. An invalid name or price, an unknown edit target or a stale version leaves the catalogue untouched.

## Related concepts

- [CMD-001 · EditOffer](../commands/cmd-001-editoffer.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [VO-001 · Money](../values/vo-001-money.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [AGG-001 · Catalogue offer](../aggregates/agg-001-catalogue-offer.md)
