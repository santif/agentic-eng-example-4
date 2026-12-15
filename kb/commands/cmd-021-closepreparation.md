---
type: Command
title: "ClosePreparation"
description: "Sales confirms pickup or an unfulfilled order for a revision."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-021"
x-spec-owner: "Fulfillment"
---
# CMD-021 · ClosePreparation

## Intent and authority

Sales confirms pickup or an unfulfilled order for a revision.

## Admission

Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
