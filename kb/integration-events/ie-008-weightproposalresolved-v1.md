---
type: Integration Event
title: "WeightProposalResolved v1"
description: "Versioned WeightProposalResolved payload for subscribers."
tags: [sales, integration-events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "IE-008"
x-spec-owner: "Sales"
x-spec-event: "WeightProposalResolved"
x-spec-subject: "shop.sales"
---
# IE-008 · WeightProposalResolved v1

## Payload and delivery

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘line’, ‘version’, ‘customer’, ‘outcome’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Boundary

Sales translates its local WeightProposalResolved fact at commit. The relay publishes the stored envelope after commit. A redelivery keeps the same identity. Subscription handlers translate the payload into local vocabulary or discard irrelevant facts.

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
