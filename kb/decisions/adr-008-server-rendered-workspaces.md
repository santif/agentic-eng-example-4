---
type: Architecture Decision Record
title: "Server-rendered workspaces"
description: "The server renders each workspace and browser enhancements preserve active edits during refresh."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:57:01Z" }
x-spec-id: "ADR-008"
x-spec-owner: "Shared"
---
# ADR-008 · Server-rendered workspaces

## Context

Shopping, editing and packing need different interaction patterns but share commercial rules.

## Decision

Use MiniJinja HTML, local CSS tokens, Echo and small JavaScript enhancements. Reconcile stable keys, retain drafts and expose conflicts.

## Alternative considered

A separate SPA per role would duplicate navigation, state mapping and frontend toolchains. Whole-page replacement discards focus and edits.

## Consequences and review trigger

Keep HTTP reads authoritative. Verify keyboard and touch interaction, focus, screen-reader behavior and network recovery separately. Revisit the rendering approach if edits must survive a full offline session.

## Related concepts

- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
- [UX-001 · Mobile market](../design/ux-001-mobile-market.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
- [UX-003 · Picking workspace](../design/ux-003-picking-workspace.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
