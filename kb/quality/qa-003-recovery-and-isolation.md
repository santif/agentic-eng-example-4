---
type: Quality Attribute
title: "Recovery and isolation"
description: "Retries and recovery must leave one business effect for each accepted action and preserve isolation between areas."
tags: [shared, quality]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:03:27Z" }
x-spec-id: "QA-003"
x-spec-owner: "Shared"
---
# QA-003 · Recovery and isolation

## Target

Zero duplicate orders, preparations, decisions or final settlements after a retry or crash. A failed write must leave no partial state. Neither area's database role may read the other's tables.

## Measurement procedure

On a disposable stack, race two equivalent requests. Expect one command acknowledgment, one change and the corresponding facts once. Change the input under the successful key and expect a conflict. Force a constraint failure and check rollback. Hold one order lock and show that a different order can proceed.

Stop the relay after publication and the subscriber after applying a message. Resume with a second worker. Inspect the lease, redelivery, recorded event ID and business result. Inject unreadable and failing messages, retry individual failures and check the intervention record. Compare installed tables, keys, column constraints, pending deadline index and grants with the storage contract.

Run competing catch-up passes and check the oldest overdue age returns to zero with one resolution. Exercise the deadline one millisecond before, at and after expiry. With the optional observer enabled, compare each completed run with the authoritative Sales outcome after a restart.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [ADR-006 · Context-owned persistence](../decisions/adr-006-context-owned-persistence.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [QRY-007 · Inspect delivery](../queries/qry-007-inspect-delivery.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
