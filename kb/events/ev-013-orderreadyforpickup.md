---
type: Domain Event
title: "OrderReadyForPickup"
description: "Sales confirmed a nonempty preparation and final amount."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-013"
x-spec-owner: "Sales"
---
# EV-013 · OrderReadyForPickup

## Business fact

Sales confirmed a nonempty preparation and final amount. Close the matching preparation and show the exact receipt to its owner. Payment and handover are outside scope.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
