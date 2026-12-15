---
type: Reaction
title: "Observe consent"
description: "In the pilot, a durable workflow waits on each open proposal and asks Sales to expire it at its deadline."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:12:53Z" }
x-spec-id: "R-006"
x-spec-owner: "Shared"
---
# R-006 · Observe consent

## Trigger

[WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md) or [WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md) arrives on the `observe` subscription to `shop.sales`. The subscription runs only when `PILOT=on`, which is off by default.

## Effect

- **Opening:** the app starts one observer workflow for the order, line and version. It retains an opening identifier beyond the framework's uniqueness and pruning windows. A duplicate or replayed opening therefore never starts a second observer. The observer [reads the proposal from Sales](../queries/qry-004-getproposal.md). If the proposal is still pending and the original deadline is still ahead, it waits for a resolution signal or for that deadline, whichever comes first. A late start never extends the wait. On waking, it asks Sales to run the [expiry check](../decisions/adr-004-scheduled-expiry-and-durable-waits.md). That check records Expired only if the proposal is still pending and the Sales clock has reached the deadline. The observer then reads the outcome.
- **Resolution:** the app sends a private signal to the observer waiting on that version. If no observer is waiting, nothing happens.

## Limits

The observer can only trigger expiry. It never approves, declines or withdraws, and a late signal cannot change the commercial result. The deadline sweep runs every second in both modes. In pilot mode the scheduler also runs observer recovery every minute and pruning daily. Expiry therefore never depends on this workflow.

## Related concepts

- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-009 · Recover live views](../requirements/fr-009-recover-live-views.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [IE-007 · WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [QRY-004 · GetProposal](../queries/qry-004-getproposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [R-007 · Sweep deadlines](r-007-sweep-deadlines.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [R-010 · Deliver a published fact](r-010-deliver-a-published-fact.md)
