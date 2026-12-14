---
type: Functional Requirement
title: "Manage catalogue"
description: "A merchandiser controls publication and commercial terms."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-001"
x-spec-owner: "Sales"
---
# FR-001 · Manage catalogue

## Required behavior

A merchandiser controls publication and commercial terms.

## Acceptance

Create a draft, publish it, change its rate and withdraw it. Another merchant editing the old version must see a conflict with the draft preserved. Withdrawal leaves placed orders intact.

## Related concepts

- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
