---
type: Domain Event
title: "ExcessWeightMeasured"
description: "A picker froze a pack beyond the authorized limit."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-005"
x-spec-owner: "Fulfillment"
---
# EV-005 · ExcessWeightMeasured

## Business fact

A picker froze a pack beyond the authorized limit. Open consent for this exact quantity and version, unless the matching withdrawal arrived first.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
