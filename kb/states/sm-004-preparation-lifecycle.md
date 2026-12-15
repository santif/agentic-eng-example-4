---
type: State Machine
title: "Preparation lifecycle"
description: "A preparation alternates between editable work and waiting for Sales until confirmation closes it."
tags: [fulfillment, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "SM-004"
x-spec-owner: "Fulfillment"
---
# SM-004 · Preparation lifecycle

## Transitions

A new preparation is open and unassigned. Claim, release and eligible takeover change who can work on it. They preserve the items and do not end the preparation.

Only an assignee with every item packed or omitted can submit. Submission locks the work and advances the submission revision. A matching correction reopens the flagged item and identifies it for the picker. Recording a new measurement or omission returns the preparation to open work. The picker can resubmit once every item is settled again.

A matching final result closes the submitted preparation, including when all items were omitted. An answer for an older submission or an already closed preparation has no effect.

## Related concepts

- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [C-012 · Submission](../concepts/c-012-submission.md)
- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
