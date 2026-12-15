---
type: Integration Event
title: "WeightProposalResolved v1"
description: "Sales tells Fulfillment the final outcome for one measured pack."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:15:04Z" }
x-spec-id: "IE-008"
x-spec-owner: "Sales"
x-spec-event: "WeightProposalResolved"
x-spec-subject: "shop.sales"
---
# IE-008 · WeightProposalResolved v1

## Payload

Contract 1 on `shop.sales`, published by Sales from [EV-008](../events/ev-008-weightproposalresolved.md).

- ‘order’, ‘line’, ‘version’ — the measured pack, not blank, with a version of at least 1.
- ‘customer’ — the subject ID of the order's owner, not blank.
- ‘outcome’ — `Approved`, `Declined`, `Expired` or `Withdrawn`. Each resolved attempt has one final outcome. Delivery can repeat.

A `Withdrawn` outcome can arrive without any earlier WeightProposalOpened, when the withdrawal reached Sales before the measurement did.

## Who receives it

- Fulfillment ([R-003](../reactions/r-003-apply-a-decision.md)) applies the outcome to the matching waiting pack through [CMD-019](../commands/cmd-019-applyweightdecision.md) and [WF-019](../workflows/wf-019-apply-weight-decision.md).
- The live feed ([R-008](../reactions/r-008-refresh-authorized-views.md)) sends a hint to picker sessions and the customer's sessions.
- When `PILOT=on`, the observer ([R-006](../reactions/r-006-observe-consent.md)) wakes the wait for that version, if one exists.

## Delivery and duplicates

Fulfillment ignores an outcome when the line is no longer waiting or now has a different version.

See [delivery and retries](../reactions/r-010-deliver-a-published-fact.md) for publication, duplicate handling and recovery.

## Related concepts

- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [CMD-019 · ApplyWeightDecision](../commands/cmd-019-applyweightdecision.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
