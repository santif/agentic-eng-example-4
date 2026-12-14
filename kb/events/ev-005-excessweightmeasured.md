---
type: Integration Event
title: "ExcessWeightMeasured"
description: "A picker froze a pack beyond the authorized limit."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-005"
x-spec-owner: "Fulfillment"
x-spec-event: "ExcessWeightMeasured"
x-spec-subject: "shop.fulfillment"
---
# EV-005 · ExcessWeightMeasured

## Business fact

A picker froze a pack beyond the authorized limit. Open consent for this exact quantity and version, unless the matching withdrawal arrived first.

## Contract

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘line’, ‘version’, ‘quantity’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
