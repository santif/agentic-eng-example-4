---
type: Workflow
title: "Record Progress"
description: "Sales checks one reported pack or omission against the order’s terms and decisions, then stores it and updates the estimate."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "WF-009"
x-spec-owner: "Sales"
---
# WF-009 · Record Progress

## Input

The workflow starts when Sales receives [LineChanged v1](../integration-events/ie-009-linechanged-v1.md) from Fulfillment and [Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md) turns it into [RecordProgress](../commands/cmd-009-recordprogress.md). The request names an order and a line and gives the pack: a quantity, a pack version and, for an omission, a reason.

Sales reads the order with its lines, reported packs and proposals and locks it until the workflow ends.

## Decision and ordering

1. **Duplicate event.** If Sales has already processed this event, the workflow ends with no effect.
2. **Order.** The order must exist. Otherwise processing fails as `missing_order`.
3. **Closed or stale.** If the order is final, or Sales already holds a pack for the line with this version or a later one, the event is ignored.
4. **Line.** The order must contain the line. Otherwise processing fails as `missing_line`.
5. **Acceptable pack.** The pack must pass every check below. Otherwise processing fails as `invalid_pack`.
   - *Decision on the line.* When the line has proposals, the one with the highest version governs. The pack’s version cannot be lower than it. While it is pending no pack is accepted. After a decline or an expiry only an omission is accepted. After an approval a real pack must carry that proposal’s version and exactly its weight. After a withdrawal the pack cannot reuse the withdrawn version.
   - *Omission.* A quantity of zero needs a reason of 1 to 128 bytes that is not blank.
   - *Real pack.* The quantity is a whole number up to 1,000,000 and carries no reason.
   - *Pieces.* The packed count cannot exceed the requested count.
   - *Weight.* The packed weight must be at least 90% of the requested weight. It must also stay within the allowance, which is the requested weight or 105% of it with the advance permission, unless the customer approved exactly this weight for this version. Equality passes both bounds.
6. **Store.** Sales replaces the pack it holds for the line. Other lines are untouched.
7. **Commit.** Sales stores the pack, marks the event as processed and records `ProgressChanged` in one transaction.

An ignored event is marked as processed and produces no fact. A failed event rolls everything back, including that mark. The delivery is then retried about a second later, and after the fifth failed delivery it is set aside for an operator.

These checks repeat on the Sales side what [Pack suitability](../rules/br-003-pack-suitability.md) already required of the picker. A failure here therefore means the two sides disagree, and it is not a normal outcome.

## Output

The [Commercial order](../aggregates/agg-003-commercial-order.md) holds the latest pack for the line, and [ProgressChanged](../events/ev-010-progresschanged.md) names the order and the customer. The customer’s open pages read the order again.

The order’s estimate now values the line at the packed quantity instead of the requested quantity or a proposed weight. An omitted line is valued at nothing. This is an estimate only. The order stays in preparation, and the final amount of [Settlement](../rules/br-005-settlement.md) is set when the picker submits the whole preparation.

For example, a line requests 750 g at $4.50 per kilogram and the estimate is $3.38. A pack of 735 g at version 1 moves the estimate to $3.31. A pack of 674 g fails as `invalid_pack` because it is below 90% of the request. A late copy of an older pack version is ignored.

## Related concepts

- [CMD-009 · RecordProgress](../commands/cmd-009-recordprogress.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
