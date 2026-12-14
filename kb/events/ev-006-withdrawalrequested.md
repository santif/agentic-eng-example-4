---
type: Integration Event
title: "WithdrawalRequested"
description: "The assignee asked to cancel a frozen version."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-006"
x-spec-owner: "Fulfillment"
x-spec-event: "WithdrawalRequested"
x-spec-subject: "shop.fulfillment"
---
# EV-006 · WithdrawalRequested

## Business fact

The assignee asked to cancel a frozen version. Resolve against the same Sales deadline and first-answer rule. Keep the pack frozen pending the reply.

## Contract

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘line’, ‘version’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
