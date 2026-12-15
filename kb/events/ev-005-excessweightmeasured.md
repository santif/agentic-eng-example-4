---
type: Domain Event
title: "ExcessWeightMeasured"
description: "A picker weighed a pack above the line's allowance, and the pack now waits for the customer."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-005"
x-spec-owner: "Fulfillment"
---
# EV-005 · ExcessWeightMeasured

## What happened

The assigned picker weighed a pack for a kg line, and the weight is above the limit the agreed terms allow without asking. The limit is the requested grams, or 105% of the requested grams when the customer gave permission in advance. A weight equal to the limit is accepted without asking. A weight below 90% of the request is refused as too light. Piece lines never produce this fact, because more pieces than requested are refused.

The pack receives a new measurement version, and Fulfillment stores the weight in whole grams. The line is then frozen: the picker cannot record, omit or replace it until Sales resolves this measurement version. While any line is waiting, the preparation is paused. The waiting time does not count toward the 15 minutes of inactivity after which another picker may take over.

## Published form

Fulfillment publishes this fact as [ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md). Sales [opens a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md) from it unless the version was withdrawn first.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
