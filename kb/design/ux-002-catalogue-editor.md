---
type: Interaction Design
title: "Catalogue editor"
description: "Let a merchandiser create and edit products inline while keeping their unsaved draft safe through a competing change."
tags: [sales, design]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "UX-002"
x-spec-owner: "Sales"
---
# UX-002 · Catalogue editor

## Interaction

Catalogue shows the product count, a collapsible creation form and an editable list. Each product has a name, sale unit, price and visibility. Creating with Draft leaves an unpublished product. Existing rows call that same visibility Withdrawn. The previous price reflects the last edit, including a change that kept the price.

## Recovery and accessibility

While someone edits a row, a competing update keeps the draft visible, shows the current price, disables Save and offers Load latest. If a name or unit changed, the price alone may look unchanged. Loading the latest version replaces the draft. Other rows can refresh independently.

The name field has a limit of 80 UTF-16 code units. The store limits the trimmed name to 80 UTF-8 bytes, so some accented names fit the field but fail on save. A blank name or invalid price also needs correction.

## Review scenario

Create and withdraw a product with the keyboard. Check a long name at 360 pixels and 200% zoom. Then enter $4.71 for grapes and select part of the text. In a second session save $4.55. Check the draft, caret, focus, scroll position and competing price before loading the latest version.

## Related concepts

- [ADR-008 · Server-rendered workspaces](../decisions/adr-008-server-rendered-workspaces.md)
- [FR-001 · Manage catalogue](../requirements/fr-001-manage-catalogue.md)
- [FR-009 · Recover live views](../requirements/fr-009-recover-live-views.md)
- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
