---
type: Domain Concept
title: "Live session"
description: "A browser sign-in shared by its tabs, with its own access to live updates."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "C-014"
x-spec-owner: "Shared"
---
# C-014 · Live session

Tabs sharing a login receive notices that their information may have changed. Each tab fetches the current view under the permissions in effect at that time. A notice carries no order details.

A separate sign-in for the same account has its own connection identity. Background updates do not keep an idle login alive. Ending a login ends access for the tabs that share it.

## Related concepts

- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
- [R-011 · Apply provider logout](../reactions/r-011-apply-provider-logout.md)
