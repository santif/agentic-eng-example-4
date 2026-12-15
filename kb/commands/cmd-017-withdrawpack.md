---
type: Command
title: "WithdrawPack"
description: "An assigned picker requests cancellation of the pending excess-weight measurement on a line at the current preparation version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "CMD-017"
x-spec-owner: "Fulfillment"
---
# CMD-017 · WithdrawPack

## Intent and authority

The assigned picker asks to withdraw a particular pack while an answer is pending. The browser supplies the signed-in picker identity. The customer API refuses this action.

## Target and inputs

Use `withdraw` with a nonblank order reference and the preparation version the picker saw. Supply the product in `line`. Fulfillment identifies the waiting measurement from the preparation. The caller cannot choose a different measurement version or outcome.

## Admission and retries

Follow the [command admission rules](../rules/br-011-command-admission.md) and the [retry rule](../rules/br-009-idempotent-intent.md). A withdrawal request alone cannot authorize a replacement. Sales can already have accepted an answer when the request arrives.

## Related concepts

- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
