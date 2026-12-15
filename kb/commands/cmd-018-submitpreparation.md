---
type: Command
title: "SubmitPreparation"
description: "An assigned picker submits a completed preparation at its current version for commercial confirmation."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "CMD-018"
x-spec-owner: "Fulfillment"
---
# CMD-018 · SubmitPreparation

## Intent and authority

The assigned picker asks Sales to check a finished preparation. The browser supplies the signed-in picker identity. The customer API refuses this action.

## Target and inputs

Use `submit` with a nonblank order reference and the preparation version the picker saw. The picker supplies neither packed quantities nor a submission revision. Fulfillment takes the recorded items and assigns the next submission revision.

## Admission and retries

Follow the [command admission rules](../rules/br-011-command-admission.md) and the [retry rule](../rules/br-009-idempotent-intent.md). Retrying an accepted submission returns the original acknowledgment even after the work closes. A corrected submission is a new action and needs a fresh key.

## Related concepts

- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
