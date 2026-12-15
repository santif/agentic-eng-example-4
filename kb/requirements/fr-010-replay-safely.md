---
type: Functional Requirement
title: "Replay safely"
description: "Retrying an interrupted command or redelivering a message produces at most one business effect."
tags: [shared, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-010"
x-spec-owner: "Shared"
---
# FR-010 · Replay safely

## Required behavior

A customer or staff member can repeat an accepted request after losing the reply without performing the action again.

## Acceptance

- The same person repeating the same action, key and equivalent input receives the original acknowledgment. Changing the input under that successful key causes a conflict.
- A refused action leaves the key free. A different person or action uses a separate key history.
- An interruption between placing an order and delivering it to the picking queue must still leave only one preparation when delivery resumes.

## Example

A customer retries a change from the same basket version, entering 450 grams as `0450.00` and then `450`. The second request repeats the first result. Changing the weight to 451 grams under that key is refused.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
