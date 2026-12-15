---
type: Command
title: "RefreshTerms"
description: "Customer supplies the current basket version."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-003"
x-spec-owner: "Sales"
---
# CMD-003 · RefreshTerms

## Intent and authority

Customer supplies the current basket version.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-003 · Refresh Terms](../workflows/wf-003-refresh-terms.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
