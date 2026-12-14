---
type: Integration Event
title: "OrderUnfulfilled"
description: "Sales confirmed that every line was omitted."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-014"
x-spec-owner: "Sales"
x-spec-event: "OrderUnfulfilled"
x-spec-subject: "shop.sales"
---
# EV-014 · OrderUnfulfilled

## Business fact

Sales confirmed that every line was omitted. Close the matching preparation. The final amount is zero and no pickup is ready.

## Contract

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘revision’, ‘customer’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
