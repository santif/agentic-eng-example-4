---
type: Command
title: "RecordProgress"
description: "A line update supplies the exact pack or omission."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-009"
x-spec-owner: "Sales"
---
# CMD-009 · RecordProgress

## Intent and authority

A line update supplies the exact pack or omission.

## Admission

Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
