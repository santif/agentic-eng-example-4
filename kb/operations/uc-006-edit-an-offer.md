---
type: Use Case
title: "Edit an offer"
description: "Merchandiser · Edit an offer."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-006"
x-spec-owner: "Sales"
---
# UC-006 · Edit an offer

## Actor and inputs

Merchandiser. Name, sale unit, decimal price, visibility and expected version. An empty product ID and version zero create a product.

## Successful path

Trim the name, update the terms and increment the version. Preserve the previous rate for the editor. Publish a change even when withdrawing.

## Refusal and ordering

Reject malformed input, then invalid_offer for a blank or oversized name or nonpositive rate. On offer_changed preserve the draft and show current terms.

## Related concepts

- [C-001 · Offer](../concepts/c-001-offer.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [FR-001 · Manage catalogue](../requirements/fr-001-manage-catalogue.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
- [CMD-001 · EditOffer](../commands/cmd-001-editoffer.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
- [QRY-002 · ListOffers](../queries/qry-002-listoffers.md)
