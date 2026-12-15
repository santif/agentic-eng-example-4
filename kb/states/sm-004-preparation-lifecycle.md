---
type: State Machine
title: "Preparation lifecycle"
description: "An open preparation accepts assigned work."
tags: [fulfillment, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "SM-004"
x-spec-owner: "Fulfillment"
---
# SM-004 · Preparation lifecycle

## Transitions

An open preparation accepts assigned work. Submission freezes all lines. A matching correction reopens the flagged line. Commercial confirmation closes only the submitted revision. Late replies leave state unchanged.

## Related concepts

- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [C-012 · Submission](../concepts/c-012-submission.md)
- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
