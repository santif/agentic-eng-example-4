---
type: Reaction
title: "Apply commercial confirmation"
description: "Triggered by PickingCorrectionRequested, OrderReadyForPickup or OrderUnfulfilled."
tags: [fulfillment, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "R-005"
x-spec-owner: "Fulfillment"
---
# R-005 · Apply commercial confirmation

## Trigger

Published integration event IE-012 · PickingCorrectionRequested v1 or IE-013 · OrderReadyForPickup v1 or IE-014 · OrderUnfulfilled v1.

## Effect

Reopen only the flagged line for a matching correction. Keep its previous measurement in the preparation history. Show the customer a delay until a revision succeeds. A matching terminal result removes work from the active queue.

## Delays and duplicates

Accept only a submitted revision equal to the outstanding revision. Ignore earlier replies and closed tasks.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-008 · Preparation](../concepts/c-008-preparation.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [IE-004 · AssignmentChanged v1](../integration-events/ie-004-assignmentchanged-v1.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [CMD-020 · ReopenLine](../commands/cmd-020-reopenline.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [CMD-021 · ClosePreparation](../commands/cmd-021-closepreparation.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
