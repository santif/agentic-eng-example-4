---
type: Functional Requirement
title: "Recover live views"
description: "Signed-in workspaces update automatically without discarding active drafts or stranding users after a disconnect."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-009"
x-spec-owner: "Shared"
---
# FR-009 · Recover live views

## Required behavior

The browser keeps shopping and staff workspaces current while people read, edit and reconnect.

## Acceptance

- A change refreshes the authorized view. Where the same control remains, the browser preserves active drafts, focus, selection, search and scroll position.
- An edit to the same record can block saving until the user loads the current version. A change to another item allows an unaffected draft to continue.
- The indicator reports a lost connection. A command from a view marked stale triggers a refresh first. Returning to the tab, reconnecting and periodic reads also recover missed updates.

## Example

Alex types $4.71 for grapes while Mira saves $4.55. Alex sees the new price alongside the draft and can choose Load latest. A customer who already selected 750 g keeps that quantity and sees the change.

## Related concepts

- [QA-001 · Live convergence](../quality/qa-001-live-convergence.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
