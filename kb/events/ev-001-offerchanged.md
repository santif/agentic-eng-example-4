---
type: Integration Event
title: "OfferChanged"
description: "A product was created or its terms or publication changed."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-001"
x-spec-owner: "Sales"
x-spec-event: "OfferChanged"
x-spec-subject: "shop.sales"
---
# EV-001 · OfferChanged

## Business fact

A product was created or its terms or publication changed. Catalogue and eligible shopping views must reread the published selection. Never infer a price from this signal.

## Contract

Version 1 on shop.sales. Payload fields after kind are ‘product’, ‘published’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [FR-001 · Manage catalogue](../requirements/fr-001-manage-catalogue.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
