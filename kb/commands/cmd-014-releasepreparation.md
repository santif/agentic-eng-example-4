---
type: Command
title: "ReleasePreparation"
description: "The assigned picker returns an editable preparation to the shared queue at its current version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "CMD-014"
x-spec-owner: "Fulfillment"
---
# CMD-014 · ReleasePreparation

## Intent and authority

The assigned picker asks to return work to the shared queue. The browser supplies the signed-in picker identity. The customer API refuses this action.

## Target and inputs

Use `release` with a nonblank order reference and the preparation version the picker saw. The request identifies the work without naming a successor. Another picker can claim it later.

## Admission and retries

Follow the [command admission rules](../rules/br-011-command-admission.md) and the [retry rule](../rules/br-009-idempotent-intent.md). A pending decision stays attached to the work. Releasing it cannot withdraw a pack.

## Related concepts

- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
