---
type: Command
title: "RecordProgress"
description: "Fulfillment reports the pack or omission recorded for one order line, and Sales is asked to update the order’s progress."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "CMD-009"
x-spec-owner: "Sales"
---
# CMD-009 · RecordProgress

## Intent and authority

This request has no human caller. Sales derives it from [LineChanged v1](../integration-events/ie-009-linechanged-v1.md), which Fulfillment publishes whenever a picker settles one line of a preparation. [Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md) performs the translation. The request asks Sales to record what was packed for the line so the customer’s estimate follows the real pack.

| Input | Meaning |
| --- | --- |
| `order` | The order reference. |
| `line` | The product reference of the order line. |
| `packed.quantity` | The packed amount in whole grams or pieces, up to 1,000,000. Zero means the line was omitted. |
| `packed.version` | The version of this line’s pack, 1 or higher. |
| `packed.reason` | Why the line was omitted. An omission needs a reason of 1 to 128 bytes that is not blank. A real pack carries no reason. |

Sales accepts the request only from an event with contract version 1 whose source is Fulfillment, received on the Sales subscription. An event that breaks one of these shapes fails before Sales reads the order.

## Admission

Sales records the identifier of each incoming event for its subscription in the same transaction as the effect. A redelivery of the same event does nothing. When processing fails, that record is rolled back with everything else and the event is delivered again.

The pack version orders the reports for one line. Sales ignores a report whose version is not higher than the pack it already holds for that line, so late or repeated reports cannot move the order backwards. [Record Progress](../workflows/wf-009-record-progress.md) decides whether the pack is acceptable.

## Related concepts

- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
