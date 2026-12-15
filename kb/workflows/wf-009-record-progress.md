---
type: Workflow
title: "Record Progress"
description: "Reject invalid terms or missing lines."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "WF-009"
x-spec-owner: "Sales"
---
# WF-009 · Record Progress

## Input

A line update supplies the exact pack or omission.

## Decision and ordering

Reject invalid terms or missing lines. Ignore stale versions and closed orders. Replace the estimate with the validated pack amount.

## Output

Replace only the reported line, then emit `ProgressChanged` for the customer. This affects the estimate. The submission workflow owns the final amount. Ignore a repeated or earlier pack without publishing again.

## Related concepts

- [CMD-009 · RecordProgress](../commands/cmd-009-recordprogress.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
