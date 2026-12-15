---
type: Bounded Context
title: "Sales"
description: "Commercial authority from publication through settlement."
tags: [sales, contexts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CTX-001"
x-spec-owner: "Sales"
---
# CTX-001 · Sales

Sales owns offers, one basket per customer, immutable purchase terms, proposals and receipts. Its language distinguishes estimated from final amounts. A preparation can report physical quantities but cannot change a price or decide customer consent.

## Boundary

Placement returns after the local order, command receipt and outbound fact commit. Preparation is eventually visible. Sales consumes measurements, withdrawals, progress and submissions. It validates each pack and responds with a decision, a correction or a commercial result. Only the customer identified on the order sees the receipt.

## Related concepts

- [ADR-001 · One public application](../decisions/adr-001-one-public-application.md)
- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [ADR-006 · Context-owned persistence](../decisions/adr-006-context-owned-persistence.md)
- [C-001 · Offer](../concepts/c-001-offer.md)
- [C-002 · Basket](../concepts/c-002-basket.md)
- [C-003 · Agreed terms](../concepts/c-003-agreed-terms.md)
- [C-004 · Commercial order](../concepts/c-004-commercial-order.md)
- [C-005 · Estimate](../concepts/c-005-estimate.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [C-007 · Receipt](../concepts/c-007-receipt.md)
- [C-013 · Principal](../concepts/c-013-principal.md)
- [C-014 · Live session](../concepts/c-014-live-session.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [C-016 · Decimal quantity](../concepts/c-016-decimal-quantity.md)
- [CTX-002 · Fulfillment](ctx-002-fulfillment.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
