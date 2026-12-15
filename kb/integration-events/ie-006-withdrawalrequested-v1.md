---
type: Integration Event
title: "WithdrawalRequested v1"
description: "Fulfillment asks Sales to cancel the proposal for one measured pack."
tags: [fulfillment, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:10:19Z" }
x-spec-id: "IE-006"
x-spec-owner: "Fulfillment"
x-spec-event: "WithdrawalRequested"
x-spec-subject: "shop.fulfillment"
---
# IE-006 · WithdrawalRequested v1

## Payload

Contract 1 on `shop.fulfillment`, published by Fulfillment from [EV-006](../events/ev-006-withdrawalrequested.md).

- ‘order’, ‘line’ — the order ID and product ID, not blank.
- ‘version’ — the measurement version to withdraw, at least 1.

## Who receives it

- Sales ([R-002](../reactions/r-002-open-or-withdraw-a-proposal.md)) resolves or pre-empts the proposal through [CMD-008](../commands/cmd-008-withdrawproposal.md) and [WF-008](../workflows/wf-008-withdraw-proposal.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to picker sessions.

## Delivery and duplicates

This message can reach Sales before the matching ExcessWeightMeasured. Sales then records the withdrawal first, and the later measurement opens nothing.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-008 · WithdrawProposal](../commands/cmd-008-withdrawproposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
