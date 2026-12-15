---
type: Integration Event
title: "WeightProposalOpened v1"
description: "Sales announces a pending weight proposal and its deadline to the customer's views and the pilot observer."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:29Z" }
x-spec-id: "IE-007"
x-spec-owner: "Sales"
x-spec-event: "WeightProposalOpened"
x-spec-subject: "shop.sales"
---
# IE-007 · WeightProposalOpened v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-007](../events/ev-007-weightproposalopened.md).

- ‘order’, ‘line’, ‘version’ — the proposal, not blank, with a version of at least 1.
- ‘customer’ — the subject ID of the order's owner, not blank.
- ‘deadline’ — Unix time in milliseconds on the Sales clock. It is ten minutes after Sales opened the proposal. At or after this time a still-pending proposal resolves as Expired.

## Who receives it

- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint only to the customer's sessions.
- When `PILOT=on`, the observer ([R-006](../reactions/r-006-observe-consent.md)) starts one durable wait until `deadline`.
- Fulfillment ignores it. The picker sees the line as waiting from its own state.

## Delivery and duplicates

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
