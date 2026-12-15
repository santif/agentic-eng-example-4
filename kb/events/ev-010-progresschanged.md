---
type: Domain Event
title: "ProgressChanged"
description: "Sales accepted an updated line result."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-010"
x-spec-owner: "Sales"
---
# EV-010 · ProgressChanged

## Business fact

Sales accepted an updated line result. The owner rereads estimated progress. A final receipt may still be pending.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [IE-010 · ProgressChanged v1](../integration-events/ie-010-progresschanged-v1.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
