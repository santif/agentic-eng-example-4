---
type: Integration Event
title: "WithdrawalRequested v1"
description: "Versioned WithdrawalRequested payload for subscribers."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-006"
x-spec-owner: "Fulfillment"
x-spec-event: "WithdrawalRequested"
x-spec-subject: "shop.fulfillment"
---
# IE-006 · WithdrawalRequested v1

## Payload and delivery

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘line’, ‘version’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Fulfillment translates its local WithdrawalRequested fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

## Related concepts

- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-008 · WithdrawProposal](../commands/cmd-008-withdrawproposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
