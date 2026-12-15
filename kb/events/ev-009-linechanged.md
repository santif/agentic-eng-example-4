---
type: Domain Event
title: "LineChanged"
description: "A preparation line was packed or omitted."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-009"
x-spec-owner: "Fulfillment"
---
# EV-009 · LineChanged

## Business fact

A preparation line was packed or omitted. Validate the quantity, reason and measurement version before showing progress.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
