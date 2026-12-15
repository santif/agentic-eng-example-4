---
type: Reaction
title: "Validate progress and submission"
description: "Sales checks each reported line and each submitted revision against the agreed terms and weight decisions."
tags: [sales, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:07:56Z" }
x-spec-id: "R-004"
x-spec-owner: "Sales"
---
# R-004 · Validate progress and submission

## Trigger

The Sales subscription receives [LineChanged v1](../integration-events/ie-009-linechanged-v1.md) or [PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md) on `shop.fulfillment`.

## When Sales accepts a line

Sales accepts a line only if all of these hold:

- The version is at least 1. It is not older than the pack Sales already holds for the line, and not the same version with different content.
- A zero quantity has a reason of 1 to 128 UTF-8 bytes. Any other quantity is a whole number with no reason.
- For a positive quantity, a piece line is no more than the requested pieces.
- A positive quantity on a kg line is at least 90% of the request. It is within the allowance in [BR-003](../rules/br-003-pack-suitability.md) and [BR-007](../rules/br-007-advance-consent.md), unless the customer approved exactly this weight for this version.
- If the line has a weight proposal, the latest one is resolved and the pack is not older than it. After an approval, any nonzero quantity must be the approved weight and version. After a decline or expiry, the quantity must be zero. A withdrawn version cannot be charged.

## Effect of a line report

Sales [records the progress](../workflows/wf-009-record-progress.md) and ignores the report if the order is final or Sales already holds the same or a newer version for the line. A valid line becomes the latest pack, and Sales records [ProgressChanged](../events/ev-010-progresschanged.md). An invalid line is refused. A refusal is treated as a [delivery failure](r-010-deliver-a-published-fact.md). The message is tried up to five times about one second apart. Then it is parked for an operator to inspect and replay with `delivery:retry`.

## Effect of a submission

Sales [confirms the order](../workflows/wf-010-confirm-order.md) and ignores the submission if the order is final or the revision is not higher than the last one checked. Otherwise Sales marks the revision as being checked and walks the order's lines in line ID order. Sales can check a submission without any earlier line reports. A pack already recorded in Sales still constrains the version and content it can accept.

- **The first line that is missing, still has a pending proposal, or breaks the rules above:** Sales records [PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md) for that line, together with ProgressChanged.
- **Every known line passes, but the submission has an extra line:** the submission is refused and parked like an invalid line.
- **Every line passes:** the submitted lines replace the recorded progress, and Sales fixes the total. It records [OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md) if any line is above zero, and [OrderUnfulfilled](../events/ev-014-orderunfulfilled.md) if every line is zero ([BR-005](../rules/br-005-settlement.md)).

## Repeated and late messages

Redeliveries are applied once. A stale line version, an old or repeated revision, and anything that arrives after the order is final change nothing. An older pack never replaces a newer one. A submission that conflicts with a newer pack Sales already holds leads to a correction.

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
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [R-010 · Deliver a published fact](r-010-deliver-a-published-fact.md)
