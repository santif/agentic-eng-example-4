---
type: Command
title: "OmitLine"
description: "Assigned picker supplies the current version, line and omission reason."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-016"
x-spec-owner: "Fulfillment"
---
# CMD-016 · OmitLine

## Intent and authority

Assigned picker supplies the current version, line and omission reason.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
