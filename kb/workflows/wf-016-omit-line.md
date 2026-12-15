---
type: Workflow
title: "Omit Line"
description: "Map explicit zero to omission."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-016"
x-spec-owner: "Fulfillment"
---
# WF-016 · Omit Line

## Input

Assigned picker supplies the current version, line and omission reason.

## Decision and ordering

Map explicit zero to omission. Refuse waiting or settled lines before checking the reason. Require a nonblank reason of at most 128 bytes. Record zero with that reason.

## Output

Settle the line at zero, preserve the reason and emit `LineChanged` and `AssignmentChanged`. Omission of an approved pack uses the reserved measurement version. A missing reason preserves the previous line state.

## Related concepts

- [CMD-016 · OmitLine](../commands/cmd-016-omitline.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
