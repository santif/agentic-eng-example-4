---
type: Use Case
title: "Expire a proposal"
description: "Resolve overdue weight proposals after a delay or interruption."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "UC-013"
x-spec-owner: "Sales"
---
# UC-013 · Expire a proposal

## Actor and inputs

The scheduler looks for due proposals. An operator can start a catch-up run for all due proposals. Each candidate identifies an order, product and measurement.

## Successful path

Sales checks the proposal again at decision time. A pending proposal at or beyond its deadline expires. Fulfillment records the omission when it receives the result. The scheduled check handles one batch of up to 64. Manual catch-up repeats while a full batch was returned.

## Refusal and ordering

A candidate that is absent, no longer pending or still early produces no expiration. Competing checks cannot resolve the same proposal twice. A delayed check never extends the time available to the customer.

## Related concepts

- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [CMD-006 · ExpireWeightProposal](../commands/cmd-006-expireweightproposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [QRY-007 · Inspect delivery](../queries/qry-007-inspect-delivery.md)
