---
type: Value Object
title: "Decision time"
description: "An instant in milliseconds comes from the database clock after locking."
tags: [shared, values]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "VO-005"
x-spec-owner: "Shared"
---
# VO-005 · Decision time

## Meaning and construction

An instant in milliseconds comes from the database clock after locking. Network time, a browser clock and the receipt timestamp of an earlier request cannot extend the window.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
