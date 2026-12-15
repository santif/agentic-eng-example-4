---
type: Use Case
title: "Submit preparation"
description: "Send a complete preparation to Sales for confirmation."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "UC-014"
x-spec-owner: "Fulfillment"
---
# UC-014 · Submit preparation

## Actor and inputs

The assigned picker checks the current preparation. Every product must be packed or omitted.

## Successful path

Choose Finish picking. The store sends the full result and locks the work while Sales checks it. A correction reopens the flagged item. Correct it and submit the whole preparation again. Confirmation removes the work from the queue.

## Refusal and ordering

An unanswered proposal or an approved weight still awaiting recording leaves the preparation unfinished. A new submission from an old view is refused. Retrying a previously accepted request with its original key returns its acknowledgment. A reply to an earlier submission cannot close a newer one.

## Related concepts

- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [CMD-018 · SubmitPreparation](../commands/cmd-018-submitpreparation.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
