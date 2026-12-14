---
type: Integration Event
title: "WeightProposalOpened"
description: "The owner has a new pending decision."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-007"
x-spec-owner: "Sales"
x-spec-event: "WeightProposalOpened"
x-spec-subject: "shop.sales"
---
# EV-007 · WeightProposalOpened

## Business fact

The owner has a new pending decision. The owner retrieves the weight and both totals. An optional observer uses the original deadline.

## Contract

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘line’, ‘version’, ‘customer’, ‘deadline’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
