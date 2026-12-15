---
type: Reaction
title: "Validate progress and submission"
description: "Triggered by LineChanged or PickingSubmitted."
tags: [sales, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "R-004"
x-spec-owner: "Sales"
---
# R-004 · Validate progress and submission

## Trigger

Published integration event IE-009 · LineChanged v1 or IE-011 · PickingSubmitted v1.

## Effect

Check each quantity and approval before displaying progress. Validate every line of a newer submission even if its progress is delayed. Send a correction or issue the final result.

## Delays and duplicates

Ignore old line versions, stale submissions and updates after settlement. Do not replace a newer recorded pack with an older one.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-004 · Commercial order](../concepts/c-004-commercial-order.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
- [IE-010 · ProgressChanged v1](../integration-events/ie-010-progresschanged-v1.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [CMD-009 · RecordProgress](../commands/cmd-009-recordprogress.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [CMD-010 · ConfirmOrder](../commands/cmd-010-confirmorder.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
