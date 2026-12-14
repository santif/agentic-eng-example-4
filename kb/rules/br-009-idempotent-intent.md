---
type: Business Rule
title: "Idempotent intent"
description: "An accepted intent retains its identity across retries."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "BR-009"
x-spec-owner: "Shared"
---
# BR-009 · Idempotent intent

Check actor and operation access before replay. The actor, operation and nonempty key of at most 100 bytes identify the command within its context. Match the full normalized input, including expected revision and defaults. Return the original response on equality even after terms change. Reject key reuse with different input. Roll back a refused operation. Deduplicate each subscribed fact by consumer and event ID.

## Example

Retry 450.0 as 450 with the original key and version. Changing it to 451 conflicts. A different actor or operation is independent.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
