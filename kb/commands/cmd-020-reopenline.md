---
type: Command
title: "ReopenLine"
description: "Sales flags a product on a submitted revision."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-020"
x-spec-owner: "Fulfillment"
---
# CMD-020 · ReopenLine

## Intent and authority

Sales flags a product on a submitted revision.

## Admission

Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
