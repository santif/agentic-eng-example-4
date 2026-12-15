---
type: Domain Event
title: "OrderUnfulfilled"
description: "Sales confirmed that every line was omitted."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-014"
x-spec-owner: "Sales"
---
# EV-014 · OrderUnfulfilled

## Business fact

Sales confirmed that every line was omitted. Close the matching preparation. The final amount is zero and no pickup is ready.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
