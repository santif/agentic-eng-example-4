---
type: Reaction
title: "Apply a decision"
description: "Fulfillment applies Sales's weight outcome to the matching waiting pack."
tags: [fulfillment, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "R-003"
x-spec-owner: "Fulfillment"
---
# R-003 · Apply a decision

## Trigger

The Fulfillment subscription receives [WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md) on `shop.sales`.

## Effect

Fulfillment [applies the outcome](../workflows/wf-019-apply-weight-decision.md) only when the line is waiting for an answer or a withdrawal, and its current measurement version equals the message's version:

- **Approved:** the line stays reserved for the approved weight. The assignee settles it by recording exactly that weight. A different weight is refused as the wrong pack, but the line can still be omitted.
- **Withdrawn:** the line becomes available again. The next weighing gets a new measurement version.
- **Declined or Expired:** the line is settled at zero with the reason `Declined` or `Expired`, and Fulfillment records [LineChanged](../events/ev-009-linechanged.md).

Each applied outcome increases the preparation version and records [AssignmentChanged](../events/ev-004-assignmentchanged.md). If no other line is still waiting, the pause ends. The time spent waiting is added back, so it does not count toward the 15 minutes of inactivity that allow a takeover ([BR-002](../rules/br-002-exclusive-assignment.md)).

## Repeated, late and invalid messages

Fulfillment records nothing when the line is not waiting, or its version differs from the message. This covers a duplicate, an outcome already applied, and a late outcome for a pack that has since been replaced. An outcome for an unknown preparation or line is refused. A refusal is treated as a delivery failure. The message is tried up to five times about one second apart. Then it is parked for an operator to inspect and replay with `delivery:retry`.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [IE-004 · AssignmentChanged v1](../integration-events/ie-004-assignmentchanged-v1.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
- [CMD-019 · ApplyWeightDecision](../commands/cmd-019-applyweightdecision.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [R-010 · Deliver a published fact](r-010-deliver-a-published-fact.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
