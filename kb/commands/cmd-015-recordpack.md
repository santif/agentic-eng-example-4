---
type: Command
title: "RecordPack"
description: "An assigned picker submits a positive whole-number pack quantity for an order line on the current preparation version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:29Z" }
x-spec-id: "CMD-015"
x-spec-owner: "Fulfillment"
---
# CMD-015 · RecordPack

## Intent and authority

The assigned picker reports a positive quantity for one item. The browser supplies the signed-in picker identity. The customer API refuses this action.

## Target and inputs

Use `measure` with a nonblank order reference and the preparation version the picker saw. Supply the product in `line` and the whole quantity in `quantity`, from 1 through 1,000,000 grams or pieces. The optional `reason` defaults to empty text. A positive quantity selects RecordPack. An approved pack still needs its exact weight recorded.

## Admission and retries

Follow the [command admission rules](../rules/br-011-command-admission.md) and the [retry rule](../rules/br-009-idempotent-intent.md). The same `measure` action handles omissions at zero. A reason on a positive quantity is discarded for packing but still matters on retry. Repeating `0450.00` as `450` with otherwise identical input returns the same acknowledgment. A changed reason or an omission under that key fails with `key_reused` before checking the current item.

## Related concepts

- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [CMD-016 · OmitLine](cmd-016-omitline.md)
