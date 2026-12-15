---
type: Domain Event
title: "PickingSubmitted"
description: "The assignee submitted every settled line as a new numbered revision."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "EV-011"
x-spec-owner: "Fulfillment"
---
# EV-011 · PickingSubmitted

## What happened

The assigned picker submitted the preparation after every line was settled, either packed or at zero with a reason. Submission is refused while any line is open or waiting for an answer. Each submission increases the revision, starting at 1. Each one carries the quantity, measurement version and reason of every line.

After submission the preparation waits for Sales. Further picker actions on it are refused as stale until Sales requests a correction or confirms the result.

## What it means in Fulfillment

A submission is a complete snapshot of the preparation. Sales [checks it on its own](../reactions/r-004-validate-progress-and-submission.md), whether or not it has already received each LineChanged, and in whatever order those arrived.

## Published form

Fulfillment publishes this fact as [PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md).

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [EV-009 · LineChanged](ev-009-linechanged.md)
