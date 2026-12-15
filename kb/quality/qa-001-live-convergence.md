---
type: Quality Attribute
title: "Live convergence"
description: "With five active sessions, target 1 second at the 95th percentile for price updates and 3 seconds for reconnects."
tags: [shared, quality]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:03:27Z" }
x-spec-id: "QA-001"
x-spec-owner: "Shared"
---
# QA-001 · Live convergence

## Target

On the local single-host stack, the 95th percentile must be at most 1,000 ms for catalogue changes and 3,000 ms for recovery after a restart of the broadcast server.

## Measurement procedure

Use five independent browser sessions. For 20 price changes, measure from the database decision timestamp in the command acknowledgment until both shopping views display the new price. Include a competing draft in another editor. The local application, database and test runner need aligned clocks.

For recovery, restart only the broadcast server four times. On each restart, time each session until its live indicator returns and it has rendered a current snapshot with the original login. Keep all 20 samples for each measurement and report the 95th percentile separately. A full stack restart and revocation timing require different measurements.

## Related concepts

- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [FR-009 · Recover live views](../requirements/fr-009-recover-live-views.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
