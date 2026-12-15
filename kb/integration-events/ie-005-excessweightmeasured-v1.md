---
type: Integration Event
title: "ExcessWeightMeasured v1"
description: "Fulfillment asks Sales to seek consent for a pack weighed above the allowance."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-005"
x-spec-owner: "Fulfillment"
x-spec-event: "ExcessWeightMeasured"
x-spec-subject: "shop.fulfillment"
---
# IE-005 · ExcessWeightMeasured v1

## Payload

Contract 1 on `shop.fulfillment`, published by Fulfillment from [EV-005](../events/ev-005-excessweightmeasured.md).

- ‘order’, ‘line’ — the order ID and product ID, not blank.
- ‘version’ — the measurement version, at least 1. Together with order and line, it identifies this exact pack.
- ‘quantity’ — the weight as a whole number of grams in a decimal string, from 1 to 1,000,000.

## Who receives it

- Sales ([R-002](../reactions/r-002-open-or-withdraw-a-proposal.md)) opens a weight proposal through [CMD-007](../commands/cmd-007-openweightproposal.md) and [WF-007](../workflows/wf-007-open-weight-proposal.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to picker sessions.

## Delivery and duplicates

Sales refuses a measurement for an unknown line, a piece line, or a weight within the allowance. Such a message is retried and then parked.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-007 · OpenWeightProposal](../commands/cmd-007-openweightproposal.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
