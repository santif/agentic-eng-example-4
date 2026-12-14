---
type: Functional Requirement
title: "Recover live views"
description: "An authorized person sees changes without losing active work."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-009"
x-spec-owner: "Shared"
---
# FR-009 · Recover live views

## Required behavior

An authorized person sees changes without losing active work.

## Acceptance

Change an offer while the merchant edits and the shopper has an open basket. Preserve both drafts. Rejoin after a connection failure, recover authoritative data and prevent stale writes. A lost signal cannot suppress a decision forever.

## Related concepts

- [QA-001 · Live convergence](../quality/qa-001-live-convergence.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
