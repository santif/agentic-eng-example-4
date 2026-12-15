---
type: Use Case
title: "Expire a proposal"
description: "Scheduler or operator · Expire a proposal."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-013"
x-spec-owner: "Sales"
---
# UC-013 · Expire a proposal

## Actor and inputs

Scheduler or operator. A due candidate identified by order, product and proposal version.

## Successful path

Recheck the proposal and authoritative time inside the Sales transaction. Commit expiry and removal from the due index together. Continue bounded batches while work remains.

## Refusal and ordering

Future, superseded and decided proposals are no-ops. Concurrent runs cannot emit a second result.

## Related concepts

- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [CMD-006 · ExpireWeightProposal](../commands/cmd-006-expireweightproposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
