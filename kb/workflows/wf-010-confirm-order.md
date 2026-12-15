---
type: Workflow
title: "Confirm Order"
description: "Sales checks every line of a submitted preparation, then either requests a correction or confirms the final total as ready for pickup or unfulfilled."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:29Z" }
x-spec-id: "WF-010"
x-spec-owner: "Sales"
---
# WF-010 · Confirm Order

## Input

The workflow starts when Sales receives [PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md) from Fulfillment and [Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md) turns it into [ConfirmOrder](../commands/cmd-010-confirmorder.md). The request names an order, gives the revision of the submission and carries one pack or omission for each line.

Sales reads the order with its lines, reported packs, proposals and status and locks it until the workflow ends.

## Decision and ordering

1. **Duplicate event.** If Sales has already processed this event, the workflow ends with no effect.
2. **Order.** The order must exist. Otherwise processing fails as `missing_order`.
3. **Closed or stale.** If the order is final, or the revision is not higher than the last revision Sales checked, the event is ignored.
4. **Checking.** Sales notes that it is checking this revision.
5. **Each order line, in product reference order.** The line passes when it has no pending proposal, the submission contains a pack for it, and that pack is acceptable under the same checks Sales applies to a single progress report. At the first line that does not pass, Sales stops and requests a correction:
   - it stores the order as being checked at this revision
   - it records `PickingCorrectionRequested` naming the order, the revision and that line
   - it records `ProgressChanged` for the customer
   - it keeps the packs it already held and sets no total
6. **Extra lines.** The submission must contain no line the order does not have. Otherwise processing fails as `unexpected_line` and nothing is stored, not even the checking note.
7. **Settle.** Sales replaces the packs it holds with the submitted ones and computes the total: for each line the price times the packed quantity, per kilogram for weight, rounded to the cent with halves rounded up, then summed. Use the [settlement rule](../rules/br-005-settlement.md) for the calculation.
   - If every line was omitted, the order becomes unfulfilled with a total of $0.00, and Sales records `OrderUnfulfilled`.
   - Otherwise the order becomes ready for pickup, and Sales records `OrderReadyForPickup` with the total.
8. **Commit.** Sales stores the order, marks the event as processed and records the facts in one transaction.

An ignored event is marked as processed and produces no fact. A failed event rolls everything back, including that mark. The delivery is then retried about a second later, and after the fifth failed delivery it is set aside for an operator.

Only one line is named in a correction, even when several are wrong. A submission with both a missing line and an extra line gets a correction, because step 5 comes first.

## Output

There are two results, and they follow [Commercial status](../states/sm-002-commercial-status.md).

**Correction requested.** The [Commercial order](../aggregates/agg-003-commercial-order.md) stays open at the checked revision. [PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md) goes to Fulfillment, which reopens the named line for the picker. [ProgressChanged](../events/ev-010-progresschanged.md) tells the customer, whose order now reads as delayed. Sales then waits for a new submission. It must carry a higher revision, because the same revision is ignored at step 3.

**Confirmed.** The order is final with its total, and exactly one of [OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md) and [OrderUnfulfilled](../events/ev-014-orderunfulfilled.md) is recorded. Fulfillment closes the preparation and the customer sees the final status and total. Every later report, measurement, withdrawal or submission for this order is ignored. The workflow, and the order’s commercial journey, end here. Payment and handover are outside the system.

Consider three test submissions sent directly to Sales for a 750 g line at $4.50 per kilogram. The customer approved 810 g at version 1. The picker's normal controls prevent substituting another weight for that approval. A submission at revision 1 with 809 g gets a correction. A submission at revision 2 with 810 g under version 2 gets another. A submission at revision 3 with 810 g under version 1 confirms the order as ready for pickup with a total of $3.65.

## Related concepts

- [CMD-010 · ConfirmOrder](../commands/cmd-010-confirmorder.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [SM-002 · Commercial status](../states/sm-002-commercial-status.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
