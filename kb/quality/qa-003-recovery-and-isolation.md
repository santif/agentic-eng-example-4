---
type: Quality Attribute
title: "Recovery and isolation"
description: "No acknowledged business operation produces a duplicate commercial effect."
tags: [shared, quality]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T01:07:34Z" }
x-spec-id: "QA-003"
x-spec-owner: "Shared"
---
# QA-003 · Recovery and isolation

No acknowledged business operation produces a duplicate commercial effect.

## Measurement

Stop the publisher after broker confirmation and the consumer after its commit. Restart a second replica. Verify one inbox effect, one preparation, one settlement and independently recoverable live delivery. Inspect backlog, oldest overdue time, failures and schema grants.

Race equivalent commands and check for one receipt and one event. Reject a changed input with the same key. Hold an order lock, observe a second writer waiting for that order and verify that another order can still be processed. Force a receipt constraint failure and verify rollback. Compare the installed tables, keys, column types and nullability with the storage contract.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [ADR-006 · Context-owned persistence](../decisions/adr-006-context-owned-persistence.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
