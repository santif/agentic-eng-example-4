---
type: Integration Event
title: "PickingCorrectionRequested"
description: "A submitted line could not be commercially confirmed."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-012"
x-spec-owner: "Sales"
x-spec-event: "PickingCorrectionRequested"
x-spec-subject: "shop.sales"
---
# EV-012 · PickingCorrectionRequested

## Business fact

A submitted line could not be commercially confirmed. Reopen the indicated line on the matching revision. Preserve the previous submission in history.

## Contract

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘revision’, ‘line’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
