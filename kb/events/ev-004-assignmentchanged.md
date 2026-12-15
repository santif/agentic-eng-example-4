---
type: Domain Event
title: "AssignmentChanged"
description: "Fulfillment saved a new version of a preparation, so pickers must reread the queue or task."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-004"
x-spec-owner: "Fulfillment"
---
# EV-004 · AssignmentChanged

## What happened

Fulfillment saved a new version of a preparation. Every accepted change to a preparation produces this fact, along with any more specific fact from the same change:

- a new preparation entered the queue
- a picker claimed, took over or released it
- the assignee recorded or omitted a line, requested a withdrawal or submitted the preparation
- Fulfillment applied a weight decision, reopened a line for correction or closed the preparation after the final result

A repeated or stale message that Fulfillment ignores does not produce this fact. A refused picker action does not produce it either.

## What it means in Fulfillment

The fact carries only the order ID. It tells pickers that the queue summary or the assignee's task detail may have changed. Every picker can see the queue, but only the assignee can see the lines of the task. Closing a preparation also produces this fact and removes it from the queue.

## Published form

Fulfillment publishes this fact as [AssignmentChanged v1](../integration-events/ie-004-assignmentchanged-v1.md).

## Related concepts

- [C-009 · Assignment](../concepts/c-009-assignment.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [IE-004 · AssignmentChanged v1](../integration-events/ie-004-assignmentchanged-v1.md)
- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
