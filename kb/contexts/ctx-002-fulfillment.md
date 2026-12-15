---
type: Bounded Context
title: "Fulfillment"
description: "Fulfillment prepares the goods for each order and reports what the store can supply."
tags: [fulfillment, contexts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:29Z" }
x-spec-id: "CTX-002"
x-spec-owner: "Fulfillment"
---
# CTX-002 · Fulfillment

Fulfillment organizes the work of picking an order. One picker at a time takes responsibility for the preparation, counts or weighs the goods and records why an item cannot be supplied. Other pickers can see a summary of the work in the queue.

## Boundary

Sales provides the agreed quantities and any allowance for extra weight. If a pack exceeds that allowance, the picker sets it aside and asks Sales for a decision. Work on other products can continue while the customer decides. The picker can also ask to withdraw a pack that is still waiting for an answer.

Fulfillment reports the packed and omitted items. Sales checks the result and either confirms it or asks the picker to correct an item. The work ends with confirmation. It does not include reserving stock or handing the order to the customer.

## Related concepts

- [ADR-001 · One public application](../decisions/adr-001-one-public-application.md)
- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [ADR-006 · Context-owned persistence](../decisions/adr-006-context-owned-persistence.md)
- [C-008 · Preparation](../concepts/c-008-preparation.md)
- [C-009 · Assignment](../concepts/c-009-assignment.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-013 · Principal](../concepts/c-013-principal.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [C-016 · Decimal quantity](../concepts/c-016-decimal-quantity.md)
- [CTX-001 · Sales](ctx-001-sales.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
