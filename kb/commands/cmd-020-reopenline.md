---
type: Command
title: "ReopenLine"
description: "A Sales correction request flags one product on a submitted revision for re-picking."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:08:40Z" }
x-spec-id: "CMD-020"
x-spec-owner: "Fulfillment"
---
# CMD-020 · ReopenLine

## Intent and authority

Sales requests a correction through the published result of checking a submission. Fulfillment translates that request for the picker. A picker cannot reopen a completed item directly.

## Target and inputs

Use the order reference, the positive submission revision and the first product Sales flagged. The submission revision identifies a complete set of items. It is independent of the preparation version a picker uses to edit work.

## Admission and retries

A repeated delivery cannot reopen the same submission twice. A request for an older submission leaves newer work intact. A missing preparation can require redelivery.

## Related concepts

- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
