---
type: Integration Event
title: "PickingSubmitted"
description: "The assignee finished a complete revision."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-011"
x-spec-owner: "Fulfillment"
x-spec-event: "PickingSubmitted"
x-spec-subject: "shop.fulfillment"
---
# EV-011 · PickingSubmitted

## Business fact

The assignee finished a complete revision. Check the whole snapshot independently of progress delivery order.

## Contract

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘revision’, ‘lines’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
