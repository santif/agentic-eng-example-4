---
type: Command
title: "TakeOverPreparation"
description: "A different picker supplies the preparation and current version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-013"
x-spec-owner: "Fulfillment"
---
# CMD-013 · TakeOverPreparation

## Intent and authority

A different picker supplies the preparation and current version.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
