---
type: Command
title: "RecordPack"
description: "Assigned picker supplies preparation, version, line and positive quantity."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-015"
x-spec-owner: "Fulfillment"
---
# CMD-015 · RecordPack

## Intent and authority

Assigned picker supplies preparation, version, line and positive quantity.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
