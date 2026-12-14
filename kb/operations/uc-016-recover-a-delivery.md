---
type: Use Case
title: "Recover a delivery"
description: "Operator · Recover a delivery."
tags: [shared, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T20:14:49Z" }
x-spec-id: "UC-016"
x-spec-owner: "Shared"
---
# UC-016 · Recover a delivery

## Actor and inputs

Operator. An isolated failure, its consumer and original event UUID. Use the broker sequence for an undecodable payload. Repair the decoder first and reuse the stored bytes.

## Successful path

Inspect lag and failed deliveries. Repair the cause. Replay just the failed subscription under the original event ID. Record the operator and remove the failure only on success.

## Refusal and ordering

A missing failure cannot manufacture a delivery. A repeated business reaction is deduplicated. A failed retry stays visible.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
