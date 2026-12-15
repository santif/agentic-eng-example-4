---
type: Command
title: "ClaimPreparation"
description: "An authenticated picker requests exclusive assignment of an unclaimed preparation at an expected version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "CMD-012"
x-spec-owner: "Fulfillment"
---
# CMD-012 · ClaimPreparation

## Intent and authority

A picker asks to take responsibility for an available preparation. The browser supplies the signed-in picker identity. The customer API refuses this action.

## Target and inputs

Use `claim` with a nonblank order reference and the preparation version the picker saw. A new preparation starts at version zero. Previously released work has its own current version.

## Admission and retries

Follow the [command admission rules](../rules/br-011-command-admission.md) and the [retry rule](../rules/br-009-idempotent-intent.md). Two pickers may ask for the same work. The current assignment and version determine who succeeds.

## Related concepts

- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
