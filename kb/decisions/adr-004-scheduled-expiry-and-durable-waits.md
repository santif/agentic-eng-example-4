---
type: Architecture Decision Record
title: "Scheduled expiry and durable waits"
description: "Sales enforces deadlines at decision time. Scheduled checks and an optional observer find work that is due."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:57:01Z" }
x-spec-id: "ADR-004"
x-spec-owner: "Shared"
---
# ADR-004 · Scheduled expiry and durable waits

## Context

A late signal or an outage must never give a customer more time to agree to a price.

## Decision

Sales reads the database clock after locking the order. Laravel schedules checks of the pending deadline index. An optional observer follows each opening and can ask Sales to expire it. Only Sales resolves the proposal. A separate Redis queue normally handles identity checks.

## Alternative considered

Making a workflow timeout authoritative would permit delivery order to decide a commercial outcome. Inline identity calls would delay other work.

## Consequences and review trigger

The observer adds stored steps and recovery without removing the scan. Preserve it for comparison and reconsider for processes with multiple independent waits. A persistent opening key is needed because framework uniqueness ends with the run. The key must outlive the broker replay window.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [R-009 · Reconcile permission](../reactions/r-009-reconcile-permission.md)
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md)
- [QRY-004 · GetProposal](../queries/qry-004-getproposal.md)
