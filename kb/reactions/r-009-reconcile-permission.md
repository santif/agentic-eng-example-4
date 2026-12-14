---
type: Reaction
title: "Reconcile permission"
description: "Triggered by Ten-second scan of active web sessions."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T20:39:57Z" }
x-spec-id: "R-009"
x-spec-owner: "Shared"
---
# R-009 · Reconcile permission

## Trigger

Ten-second scan of active web sessions.

## Effect

Dispatch only an opaque handle when the last successful check is at least fifteen seconds old and still fresh. Stop enqueueing at the sixty-second authority limit. Recheck current issuer authority. Refresh only a matching login generation. Revoke on known permission loss.

## Delays and duplicates

A delayed job cannot recreate a logged-out handle. If authority stays unavailable, protected access expires at the freshness limit.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [FR-007 · Protect customer and staff access](../requirements/fr-007-protect-customer-and-staff-access.md)
- [QA-002 · Authority freshness](../quality/qa-002-authority-freshness.md)
