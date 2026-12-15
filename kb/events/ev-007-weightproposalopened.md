---
type: Domain Event
title: "WeightProposalOpened"
description: "The owner has a new pending decision."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-007"
x-spec-owner: "Sales"
---
# EV-007 · WeightProposalOpened

## Business fact

The owner has a new pending decision. The owner retrieves the weight and both totals. An optional observer uses the original deadline.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [IE-007 · WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
