---
type: Command
title: "WithdrawProposal"
description: "Fulfillment withdraws a measurement, and Sales is asked to close the matching proposal or prevent it from opening."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "CMD-008"
x-spec-owner: "Sales"
---
# CMD-008 · WithdrawProposal

## Intent and authority

This request has no human caller. Sales derives it from [WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md), which Fulfillment publishes when a picker takes back a pack that was waiting for the customer’s decision. [Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md) performs the translation. The request asks Sales to stop asking the customer about that measurement.

| Input | Meaning |
| --- | --- |
| `order` | The order reference. |
| `line` | The product reference of the order line. |
| `version` | The measurement version on that line, 1 or higher. |

The three inputs form the [Proposal identity](../values/vo-004-proposal-identity.md) of the measurement being withdrawn. The request carries no weight.

Sales accepts the request only from an event with contract version 1 whose source is Fulfillment, received on the Sales subscription. An event with a blank reference or version 0 fails before Sales reads the order.

## Admission

Sales records the identifier of each incoming event for its subscription in the same transaction as the effect. A redelivery of the same event does nothing. When processing fails, that record is rolled back with everything else and the event is delivered again.

The withdrawal may arrive before the measurement it withdraws, because the two events are delivered independently. [Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md) handles both orders of arrival and never changes a proposal that already has an outcome.

## Related concepts

- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
