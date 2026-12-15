---
type: Command
title: "TakeOverPreparation"
description: "An authenticated picker requests reassignment of another picker's inactive preparation at its current version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "CMD-013"
x-spec-owner: "Fulfillment"
---
# CMD-013 · TakeOverPreparation

## Intent and authority

A picker asks to take over another picker's inactive preparation. The browser supplies the signed-in picker identity. The customer API refuses this action.

## Target and inputs

Use `takeover` with a nonblank order reference and the preparation version the picker saw. The request identifies the work. The store determines inactivity using recorded activity and waits. The caller cannot supply the elapsed time.

## Admission and retries

Follow the [command admission rules](../rules/br-011-command-admission.md) and the [retry rule](../rules/br-009-idempotent-intent.md). Eligibility in the queue is a hint. The preparation must still allow edits when the request is decided.

## Related concepts

- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
