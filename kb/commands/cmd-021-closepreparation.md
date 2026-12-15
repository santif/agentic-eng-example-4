---
type: Command
title: "ClosePreparation"
description: "A confirmed pickup or unfulfilled Sales settlement requests closure of the matching submitted preparation revision."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:08:40Z" }
x-spec-id: "CMD-021"
x-spec-owner: "Fulfillment"
---
# CMD-021 · ClosePreparation

## Intent and authority

Fulfillment asks to close work when Sales confirms the order as ready for pickup or unfulfilled. The picker can submit the preparation and cannot confirm the commercial result.

## Target and inputs

Both confirmations supply an order reference and a positive submission revision. The local command needs just those two fields. The customer's identity and any final amount belong to Sales.

## Admission and retries

A missing preparation can require redelivery. Only the matching outstanding submission can close. A repeat or a response to a previous revision leaves the current work alone.

## Related concepts

- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
