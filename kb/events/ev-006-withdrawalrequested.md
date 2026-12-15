---
type: Domain Event
title: "WithdrawalRequested"
description: "The assignee asked to cancel a pack that is still waiting for the customer's answer."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-006"
x-spec-owner: "Fulfillment"
---
# EV-006 · WithdrawalRequested

## What happened

The assigned picker asked to withdraw the pack that is waiting for the customer's answer. This is possible only while the line is waiting for an answer. A second request for the same pack is refused because nothing is waiting any more.

The request does not release the line. The pack stays frozen and the preparation stays paused until Fulfillment receives Sales's result for that measurement version. Sales may record the pack as withdrawn. If the customer answered first or the deadline had already passed, the earlier approval, decline or expiry stands. Fulfillment then applies whichever outcome arrives.

## Published form

Fulfillment publishes this fact as [WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md).

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
