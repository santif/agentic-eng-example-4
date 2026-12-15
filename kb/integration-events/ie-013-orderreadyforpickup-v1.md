---
type: Integration Event
title: "OrderReadyForPickup v1"
description: "Sales announces the confirmed final amount and lets Fulfillment close the preparation."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-013"
x-spec-owner: "Sales"
x-spec-event: "OrderReadyForPickup"
x-spec-subject: "shop.sales"
---
# IE-013 · OrderReadyForPickup v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-013](../events/ev-013-orderreadyforpickup.md).

- ‘order’ — the order ID, not blank.
- ‘revision’ — the submitted revision that Sales confirmed, at least 1.
- ‘customer’ — the subject ID of the order's owner, not blank.
- ‘total’ — the final amount in USD, as a decimal string with at most two places, zero or more.

## Who receives it

- Fulfillment ([R-005](../reactions/r-005-apply-commercial-confirmation.md)) closes the preparation through [CMD-021](../commands/cmd-021-closepreparation.md) and [WF-021](../workflows/wf-021-close-preparation.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to picker sessions and the customer's sessions.

## Delivery and duplicates

Fulfillment ignores the result unless the preparation is submitted at exactly this revision. A preparation that is already closed stays closed.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-021 · ClosePreparation](../commands/cmd-021-closepreparation.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
