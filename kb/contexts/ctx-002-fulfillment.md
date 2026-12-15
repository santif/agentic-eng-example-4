---
type: Bounded Context
title: "Fulfillment"
description: "Physical authority from queue admission through packing confirmation."
tags: [fulfillment, contexts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CTX-002"
x-spec-owner: "Fulfillment"
---
# CTX-002 · Fulfillment

One preparation corresponds to one placed order. Fulfillment manages assignments, physical measurements, shortages, freezes and submission revisions. A picker may work on other lines while waiting. The queue exposes a summary. Detailed work belongs to the current assignee.

## Boundary

Work starts from a committed placement. An excess reading requests a decision from Sales. The matching answer permits packing, omission or another measurement. A complete snapshot awaits commercial confirmation. Keep history through release and reassignment. No stock reservation or physical handover is modeled.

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
