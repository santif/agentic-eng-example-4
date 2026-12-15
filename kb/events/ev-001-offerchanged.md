---
type: Domain Event
title: "OfferChanged"
description: "A merchant created an offer or saved a change to its name, unit, price or publication."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-001"
x-spec-owner: "Sales"
---
# EV-001 · OfferChanged

## What happened

A merchant created a product offer or saved a new version of an existing one. Any accepted edit counts, whether it changed the name, the unit, the price or whether the offer is published. The fact becomes true when Sales commits the new offer version. A refused edit records nothing, for example when the merchant edited an outdated version or entered an invalid name or price.

## What it means in Sales

The fact names the product and says whether the offer is now published. It does not carry the name, unit or price. Nothing else changes with it: a basket keeps the terms it captured until its customer refreshes them, and a placed order keeps its agreed terms. Anyone who needs the current terms reads the catalogue.

## Published form

Sales publishes this fact as [OfferChanged v1](../integration-events/ie-001-offerchanged-v1.md).

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [FR-001 · Manage catalogue](../requirements/fr-001-manage-catalogue.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [IE-001 · OfferChanged v1](../integration-events/ie-001-offerchanged-v1.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
