---
type: Use Case
title: "Record a pack"
description: "Record the actual quantity or explain why an item cannot be supplied."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-010"
x-spec-owner: "Fulfillment"
---
# UC-010 · Record a pack

## Actor and inputs

The assigned picker selects an open item and enters whole pieces or grams. To omit it, choose a reason and confirm.

## Successful path

Record the quantity. A suitable pack completes the item. A weight beyond the authorized limit waits for a customer decision. The picker can continue with other items. After approval, record that exact pack or omit it with a reason.

## Refusal and ordering

The store checks the preparation and assignment before the item. An already settled or waiting item cannot be changed. A different weight cannot replace an approved pack. Invalid quantities and missing omission reasons leave the work unchanged.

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
