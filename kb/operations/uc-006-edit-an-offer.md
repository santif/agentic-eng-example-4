---
type: Use Case
title: "Edit an offer"
description: "Create, publish, change or withdraw a product."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-006"
x-spec-owner: "Sales"
---
# UC-006 · Edit an offer

## Actor and inputs

A merchandiser supplies a product name, sale unit, dollar rate and visibility. An existing offer also carries the version shown to the editor.

## Successful path

Create the product as a draft or publish it immediately. On a later save, the store trims the name, retains the previous price and updates the offer. Withdrawing the product removes it from the market while preserving existing orders.

## Refusal and ordering

Malformed input is refused before a save. A nonpositive rate or a trimmed name that is empty or longer than 80 bytes is invalid. A competing save makes the displayed version stale. The editor retains the draft so the merchandiser can compare and reload.

## Related concepts

- [C-001 · Offer](../concepts/c-001-offer.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [FR-001 · Manage catalogue](../requirements/fr-001-manage-catalogue.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
- [CMD-001 · EditOffer](../commands/cmd-001-editoffer.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
- [QRY-002 · ListOffers](../queries/qry-002-listoffers.md)
