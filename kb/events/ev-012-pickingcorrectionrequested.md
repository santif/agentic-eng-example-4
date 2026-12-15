---
type: Domain Event
title: "PickingCorrectionRequested"
description: "A submitted line could not be commercially confirmed."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-012"
x-spec-owner: "Sales"
---
# EV-012 · PickingCorrectionRequested

## Business fact

A submitted line could not be commercially confirmed. Reopen the indicated line on the matching revision. Preserve the previous submission in history.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
