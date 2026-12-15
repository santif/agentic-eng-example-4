---
type: Workflow
title: "Apply Weight Decision"
description: "Apply the result only to the matching measurement that is still waiting."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:18Z" }
x-spec-id: "WF-019"
x-spec-owner: "Fulfillment"
---
# WF-019 · Apply Weight Decision

## Trigger and state

Sales has resolved a proposal. Fulfillment uses the order, product, measurement version, outcome and current time. The decision can arrive while the work has no assignee.

## Process

1. Fail delivery if the preparation is missing (`missing_order`) or the item is absent (`missing_line`).
2. Ignore a different measurement version or a line that is no longer awaiting an answer or withdrawal. The stored preparation stays unchanged.
3. Apply the result to the matching weight. Approval reserves the exact pack for the picker to record or omit. Withdrawal makes the item available for a new attempt. Decline or expiry settles it at zero and records `LineChanged` with the outcome as reason.
4. Keep the measurement version. Advance the preparation version and record `AssignmentChanged`.

If another wait remains, inactivity stays paused. When the last wait ends, discount the paused interval and resume counting from the previous activity. Only a new picker action starts a fresh interval.

## Related concepts

- [CMD-019 · ApplyWeightDecision](../commands/cmd-019-applyweightdecision.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [WF-005 · Answer Weight Proposal](wf-005-answer-weight-proposal.md)
