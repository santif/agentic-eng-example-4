---
type: Command
title: "ClaimPreparation"
description: "Picker identifies an available preparation and expected version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-012"
x-spec-owner: "Fulfillment"
---
# CMD-012 · ClaimPreparation

## Intent and authority

Picker identifies an available preparation and expected version.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
