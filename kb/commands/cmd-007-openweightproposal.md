---
type: Command
title: "OpenWeightProposal"
description: "Fulfillment reports a measured weight above the agreed limit, and Sales is asked to open a proposal for that measurement."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "CMD-007"
x-spec-owner: "Sales"
---
# CMD-007 · OpenWeightProposal

## Intent and authority

This request has no human caller. Sales derives it from [ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md), which Fulfillment publishes when a picker weighs a pack above what the order allows. [Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md) performs the translation. The request asks Sales to put the measured weight to the customer as a proposal.

| Input | Meaning |
| --- | --- |
| `order` | The order reference. |
| `line` | The product reference of the order line. |
| `version` | The measurement version on that line, 1 or higher. |
| `quantity` | The measured weight in whole grams, from 1 to 1,000,000. |

Sales accepts the request only from an event with contract version 1 whose source is Fulfillment, received on the Sales subscription. An event with a blank reference, version 0 or a weight outside that range fails before Sales reads the order.

## Admission

Sales records the identifier of each incoming event for its subscription in the same transaction as the effect. A redelivery of the same event does nothing. When processing fails, that record is rolled back with everything else and the event is delivered again.

The order, line and version identify the proposal. A different event that repeats a measurement Sales already knows is ignored, so a proposal’s ten minutes never restart. [Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md) decides whether the measurement opens a proposal.

## Related concepts

- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
