---
type: Integration Event
title: "LineChanged"
description: "A preparation line was packed or omitted."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-009"
x-spec-owner: "Fulfillment"
x-spec-event: "LineChanged"
x-spec-subject: "shop.fulfillment"
---
# EV-009 · LineChanged

## Business fact

A preparation line was packed or omitted. Validate the quantity, reason and measurement version before showing progress.

## Contract

Version 1 on shop.fulfillment. Payload fields after kind are ‘order’, ‘line’, ‘packed’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
