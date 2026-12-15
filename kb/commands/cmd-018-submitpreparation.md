---
type: Command
title: "SubmitPreparation"
description: "Assigned picker supplies the current preparation version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-018"
x-spec-owner: "Fulfillment"
---
# CMD-018 · SubmitPreparation

## Intent and authority

Assigned picker supplies the current preparation version.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
