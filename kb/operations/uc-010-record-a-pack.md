---
type: Use Case
title: "Record a pack"
description: "Picker · Record a pack."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-010"
x-spec-owner: "Fulfillment"
---
# UC-010 · Record a pack

## Actor and inputs

Picker. Assigned, open preparation, current version, product and actual quantity. Supply a reason for zero.

## Successful path

Record the suitable amount, omit with reason, or freeze the excess measurement and keep other lines open. On approval record exactly the frozen amount or omit.

## Refusal and ordering

Check assignment before missing_line, line_settled, waiting, wrong_pack, reason_required and quantity bounds. Refusals consume no version.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [CMD-015 · RecordPack](../commands/cmd-015-recordpack.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [CMD-016 · OmitLine](../commands/cmd-016-omitline.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
