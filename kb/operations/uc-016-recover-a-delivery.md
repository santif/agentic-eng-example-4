---
type: Use Case
title: "Recover a delivery"
description: "Retry a failed delivery for just the affected subscription."
tags: [shared, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:11:17Z" }
x-spec-id: "UC-016"
x-spec-owner: "Shared"
---
# UC-016 · Recover a delivery

## Actor and inputs

An operator checks delivery counts with `infra/run delivery:inspect`. Find the affected subscription and event ID in the worker log. For a rejected message use the logged stream sequence. The subscription is `sales`, `fulfillment`, `live` or `observe`.

## Successful path

1. Identify and correct the cause. A failed measurement can leave a picker waiting without a customer deadline. A failed progress report can leave an item missing from the customer's view. A failed submission can leave the work locked.
2. Run `infra/run delivery:retry CONSUMER EVENT_UUID` for a stored failure or `infra/run delivery:retry CONSUMER sequence-N` for rejected bytes, replacing the placeholders with the logged values. The latter attempts to decode the original bytes again.
3. After successful processing, the store removes the failure and records the intervention under the local operator name. Check the retry record, remaining counts and actual result in the affected areas.

## Refusal and ordering

A missing record cannot create a delivery. A failed attempt leaves the failure available. Business consumers recognize previously applied events. Retrying the observer requires enabling it.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [QRY-007 · Inspect delivery](../queries/qry-007-inspect-delivery.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
