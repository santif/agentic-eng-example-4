---
type: Integration Event
title: "PickingCorrectionRequested v1"
description: "Sales asks Fulfillment to redo one line of a specific submitted revision."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-012"
x-spec-owner: "Sales"
x-spec-event: "PickingCorrectionRequested"
x-spec-subject: "shop.sales"
---
# IE-012 · PickingCorrectionRequested v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-012](../events/ev-012-pickingcorrectionrequested.md).

- ‘order’ — the order ID, not blank.
- ‘revision’ — the submitted revision that Sales could not confirm, at least 1.
- ‘line’ — the product ID of the line to redo, not blank.

## Who receives it

- Fulfillment ([R-005](../reactions/r-005-apply-commercial-confirmation.md)) reopens the line through [CMD-020](../commands/cmd-020-reopenline.md) and [WF-020](../workflows/wf-020-reopen-line.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to picker sessions. The customer is told through the ProgressChanged message that Sales publishes with it.

## Delivery and duplicates

Fulfillment ignores a correction unless the preparation is submitted at exactly this revision.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-020 · ReopenLine](../commands/cmd-020-reopenline.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
