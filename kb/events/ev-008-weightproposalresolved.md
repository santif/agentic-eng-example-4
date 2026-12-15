---
type: Domain Event
title: "WeightProposalResolved"
description: "A measurement version received its only final outcome: approved, declined, expired or withdrawn."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:07:56Z" }
x-spec-id: "EV-008"
x-spec-owner: "Sales"
---
# EV-008 · WeightProposalResolved

## What happened

Sales recorded the final outcome for one measurement version. Only the first resolution counts ([BR-004](../rules/br-004-first-resolution.md)):

| Cause | Before the deadline | At or after the deadline |
| --- | --- | --- |
| The customer approves | Approved | Expired |
| The customer declines | Declined | Expired |
| The picker's withdrawal reaches Sales | Withdrawn | Expired |
| An expiry check by the scheduler, the manual command or the observer | no change | Expired |

A withdrawal can reach Sales before the measurement. In that case Sales records Withdrawn without a weight or deadline, and a later measurement for that version opens nothing. This is the only case where this fact has no matching WeightProposalOpened.

A new answer to a resolved proposal is refused as already resolved. A later withdrawal or expiry check changes nothing. If an answer is decided at or after the deadline while the proposal is still pending, the customer receives an acknowledgment showing Expired.

## What it means in Sales

- **Approved:** Sales can accept this exact weight for this version.
- **Declined or expired:** the line counts as zero.
- **Withdrawn:** this version cannot be charged, and the picker may weigh a new pack.

## Published form

Sales publishes this fact as [WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md). Fulfillment [applies the outcome](../reactions/r-003-apply-a-decision.md) to the waiting pack.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-003 · Answer proposal](../operations/uc-003-answer-proposal.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [EV-007 · WeightProposalOpened](ev-007-weightproposalopened.md)
