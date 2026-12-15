---
type: Functional Requirement
title: "Manage catalogue"
description: "A merchandiser can create products, update their terms and control what shoppers can buy."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-001"
x-spec-owner: "Sales"
---
# FR-001 · Manage catalogue

## Required behavior

A merchandiser adds an offer, chooses whether to publish it and can later change its name, price, sale unit or visibility.

## Acceptance

- Customers can select only published offers. Staff can still edit an unpublished one. The catalogue retains the previous price after an edit, even if the price stayed the same.
- A name must contain text and fit in 80 bytes after trimming. The price must be positive, in dollars per piece or kilogram, with at most two decimal places.
- An edit based on an older version cannot overwrite a newer one. The editor can load the latest offer. Changes never reprice an existing order.

## Example

Withdrawing grapes removes them from the market. A basket that already contains grapes shows them as unavailable. The merchandiser can publish the same offer again.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
