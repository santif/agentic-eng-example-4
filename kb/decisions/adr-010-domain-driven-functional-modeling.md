---
type: Architecture Decision Record
title: "Domain-driven functional modeling"
description: "Compose local workflows and keep read and write models separate."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "ADR-010"
x-spec-owner: "Shared"
---
# ADR-010 · Domain-driven functional modeling

## Context

A storefront serves several roles. Sales decides what a customer authorized. Fulfillment decides how to prepare it. A single mutable store interface obscured which operation needed which facts.

## Decision

Describe each intent, its workflow and its allowed results. A decision consumes explicit inputs and returns the next state and local facts. Resolve expected refusals in domain types. The adapter obtains time and identities, persists a command acknowledgment for a successful user request and translates outgoing facts. The receiving context constructs its own command. A long wait persists business state between independent decisions.

Give reads separate types and scoped SQL on the same store. A write acknowledges the committed command, including the commercial outcome for an answer. The current order view comes from a separate query.

## Alternatives and consequences

Separate read databases would introduce lag for a customer waiting for a response. A generic repository would let a workflow change unrelated state. Keep ports small and the shared kernel limited to jointly governed values. Each write port locks the affected root and converts individual columns to domain states. Checkout also protects its offer reads. Keep lock ordering and transaction boundaries explicit when adding a workflow. A workflow engine remains optional for technical coordination. Reconsider separate read storage if read load starts to interfere with writes.

## Related concepts

- [ADR-001 · One public application](adr-001-one-public-application.md)
- [ADR-002 · Transactional integration](adr-002-transactional-integration.md)
- [ADR-004 · Scheduled expiry and durable waits](adr-004-scheduled-expiry-and-durable-waits.md)
- [ADR-006 · Context-owned persistence](adr-006-context-owned-persistence.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [AGG-001 · Catalogue offer](../aggregates/agg-001-catalogue-offer.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [QRY-001 · GetShop](../queries/qry-001-getshop.md)
- [QRY-002 · ListOffers](../queries/qry-002-listoffers.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
- [QRY-004 · GetProposal](../queries/qry-004-getproposal.md)
- [QRY-005 · ListDueProposals](../queries/qry-005-listdueproposals.md)
- [QRY-006 · ListPreparations](../queries/qry-006-listpreparations.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
