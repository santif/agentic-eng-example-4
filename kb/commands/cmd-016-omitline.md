---
type: Command
title: "OmitLine"
description: "An assigned picker submits a zero quantity and shortage reason for an order line on the current preparation version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:29Z" }
x-spec-id: "CMD-016"
x-spec-owner: "Fulfillment"
---
# CMD-016 · OmitLine

## Intent and authority

The assigned picker explains why a product cannot be supplied. The browser supplies the signed-in picker identity. The customer API refuses this action.

## Target and inputs

Use `measure` with a nonblank order reference and the preparation version the picker saw. Supply the product in `line`, set `quantity` to zero and provide a nonblank `reason` of at most 128 UTF-8 bytes. A missing reason decodes as empty text. The workflow checks the assignment and item before the reason.

## Admission and retries

Follow the [command admission rules](../rules/br-011-command-admission.md) and the [retry rule](../rules/br-009-idempotent-intent.md). Zero selects OmitLine. A positive quantity selects RecordPack. Both share the same key history because they use `measure`. Changing a successful measurement into an omission under its original key fails with `key_reused`, before checking the preparation version or waiting state.

## Related concepts

- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [CMD-015 · RecordPack](cmd-015-recordpack.md)
