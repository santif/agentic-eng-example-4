---
type: Domain Concept
title: "Live session"
description: "A revocable channel bound to one browser login."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "C-014"
x-spec-owner: "Shared"
---
# C-014 · Live session

An opaque handle spans tabs of the same login. Two logins for one subject have different handles. The login expires independently of socket traffic. Updates carry only a source and revision, with a fresh access check before data is returned.

## Related concepts

- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
