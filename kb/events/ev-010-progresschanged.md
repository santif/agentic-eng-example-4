---
type: Integration Event
title: "ProgressChanged"
description: "Sales accepted an updated line result."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-010"
x-spec-owner: "Sales"
x-spec-event: "ProgressChanged"
x-spec-subject: "shop.sales"
---
# EV-010 · ProgressChanged

## Business fact

Sales accepted an updated line result. The owner rereads estimated progress. A final receipt may still be pending.

## Contract

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘customer’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
