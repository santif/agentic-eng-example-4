---
type: Domain Event
title: "LineChanged"
description: "A preparation line was settled with a packed quantity or at zero with a reason."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:04:38Z" }
x-spec-id: "EV-009"
x-spec-owner: "Fulfillment"
---
# EV-009 · LineChanged

## What happened

A line in a preparation was settled in one of these ways:

- The picker recorded a pack within the allowance.
- The picker re-recorded exactly the weight the customer approved.
- The picker omitted the line with a reason of 1 to 128 UTF-8 bytes.
- Fulfillment applied a declined or expired outcome, which settles the line at zero with the reason `Declined` or `Expired`.

The settled line has a quantity, a measurement version and a reason. The quantity is in grams for a kg line and in pieces for a piece line. The reason is empty whenever the quantity is above zero. A settled line cannot change again unless Sales asks for a correction of that line. The replacement then has a higher version.

## What it means in Fulfillment

Fulfillment considers the line done. Sales does not take that on trust: it [checks the line](../reactions/r-004-validate-progress-and-submission.md) against the agreed terms and its own weight decisions before showing progress to the customer.

## Published form

Fulfillment publishes this fact as [LineChanged v1](../integration-events/ie-009-linechanged-v1.md).

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
- [EV-011 · PickingSubmitted](ev-011-pickingsubmitted.md)
