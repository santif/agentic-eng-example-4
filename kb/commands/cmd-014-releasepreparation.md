---
type: Command
title: "ReleasePreparation"
description: "The current picker supplies a preparation and version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-014"
x-spec-owner: "Fulfillment"
---
# CMD-014 · ReleasePreparation

## Intent and authority

The current picker supplies a preparation and version.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
