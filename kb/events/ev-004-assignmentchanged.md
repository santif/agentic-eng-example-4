---
type: Integration Event
title: "AssignmentChanged"
description: "The current queue or assigned work changed."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-004"
x-spec-owner: "Fulfillment"
x-spec-event: "AssignmentChanged"
x-spec-subject: "shop.fulfillment"
---
# EV-004 · AssignmentChanged

## Business fact

The current queue or assigned work changed. Pickers refresh summaries and only the assignee can read the detailed task. This fact also covers removal from the queue.

## Contract

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [C-009 · Assignment](../concepts/c-009-assignment.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
