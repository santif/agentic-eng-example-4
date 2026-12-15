---
type: Use Case
title: "Submit preparation"
description: "Picker · Submit preparation."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-014"
x-spec-owner: "Fulfillment"
---
# UC-014 · Submit preparation

## Actor and inputs

Picker. Assigned preparation, latest version and a settled result for every line.

## Successful path

Advance the submission revision and send a complete snapshot. Lock edits until Sales accepts or flags a line. A corrected revision preserves past attempts.

## Refusal and ordering

Refuse unfinished when any line remains open. Refuse stale_task after submission. An outdated response cannot close the task.

## Related concepts

- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [CMD-018 · SubmitPreparation](../commands/cmd-018-submitpreparation.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
