---
type: Quality Attribute
title: "Live convergence"
description: "At five sessions aim for a one-second update p95 and a three-second reconnect p95."
tags: [shared, quality]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "QA-001"
x-spec-owner: "Shared"
---
# QA-001 · Live convergence

At five sessions aim for a one-second update p95 and a three-second reconnect p95.

## Measurement

Use twenty competing price changes and four real broadcast restarts across five independent sessions. Measure command timestamp through current visible state and restart request through authorized resubscription plus reread. Record samples and p95 separately from security maxima.

## Related concepts

- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [FR-009 · Recover live views](../requirements/fr-009-recover-live-views.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
