---
okf_version: "0.3"
title: "The Shop"
description: "A local produce market for pickup orders."
---

# The Shop

One store sells produce for pickup in US dollars. [Sales](contexts/ctx-001-sales.md) records what the customer agrees to buy. [Fulfillment](contexts/ctx-002-fulfillment.md) prepares the goods. Sales checks the result and confirms the amount.

**Why does the store ask about 788 g of grapes?** A customer orders 750 g and allows up to 5% extra. The [allowance](rules/br-007-advance-consent.md) covers 787 whole grams. At 788 g the picker sets the pack aside. The [customer's choice](operations/uc-003-answer-proposal.md) determines whether that pack can be supplied. Follow the [answer process](workflows/wf-005-answer-weight-proposal.md) or read how the [receipt](concepts/c-007-receipt.md) shows the result.

**Who can change an order?** Customers edit a basket before placement. The store has no action for canceling or rewriting a placed order. A merchandiser manages offers without access to customer orders. A picker can work on several preparations and sees item details only on assigned work. The process ends at confirmation. Payments, delivery, substitutions, inventory reservations, a notification inbox and physical handover are outside the application.

Choose the section that answers your question. Each directory opens with a short guide to what belongs there. Define each fact once and link to it wherever it matters.

# Explore the market

- [Contexts](contexts/index.md) - Responsibilities and where they end.
- [Concepts](concepts/index.md) - What words mean in the store and its supporting systems.
- [Requirements](requirements/index.md) - Observable goals and acceptance conditions.
- [Rules](rules/index.md) - Invariants and executable boundaries.
- [Operations](operations/index.md) - Actors, inputs, outcomes and refusal order.
- [Commands](commands/index.md) - Requests and authority.
- [Workflows](workflows/index.md) - Processes from the initiating request through decisions and outcomes.
- [Queries](queries/index.md) - Authorized read models.
- [Events](events/index.md) - Domain facts returned by workflows.
- [Integration events](integration-events/index.md) - Versioned payloads and delivery.
- [Aggregates](aggregates/index.md) - Consistency boundaries.
- [State machines](states/index.md) - Permitted transitions.
- [Value objects](values/index.md) - Meaning and constraints.
- [Reactions](reactions/index.md) - Responses to messages, scheduled checks and external signals.
- [Design](design/index.md) - Workspace review scenarios.
- [Quality](quality/index.md) - Quantified targets and measurement methods.

# Maintain the system

- [Decisions](decisions/index.md) - Context, choice, alternatives and consequences.
- [Computations](computations/index.md) - Reproducible calculations and receipt contracts.
- [Governance](governance/index.md) - Authoring and trust.
- [History](log.md) - Changes in scope and behavior.
