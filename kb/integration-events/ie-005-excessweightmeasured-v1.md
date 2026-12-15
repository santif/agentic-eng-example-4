---
type: Integration Event
title: "ExcessWeightMeasured v1"
description: "Versioned ExcessWeightMeasured payload for subscribers."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-005"
x-spec-owner: "Fulfillment"
x-spec-event: "ExcessWeightMeasured"
x-spec-subject: "shop.fulfillment"
---
# IE-005 · ExcessWeightMeasured v1

## Payload and delivery

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘line’, ‘version’, ‘quantity’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Fulfillment translates its local ExcessWeightMeasured fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-007 · OpenWeightProposal](../commands/cmd-007-openweightproposal.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
