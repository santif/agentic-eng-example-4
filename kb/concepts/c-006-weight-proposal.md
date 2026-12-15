---
type: Domain Concept
title: "Weight proposal"
description: "A time-limited choice about one specific pack that exceeds the authorized weight."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "C-006"
x-spec-owner: "Sales"
---
# C-006 · Weight proposal

Sales offers the customer a particular weight at the agreed rate and shows how accepting or declining would affect the order. The customer has ten minutes from the opening of the proposal. Approval applies only to that pack. Decline or expiry leaves the item out.

A picker can ask to withdraw the proposal while it is pending. If withdrawal wins, the picker can try another pack. Even a pack of the same weight is a separate attempt.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
- [VO-005 · Decision time](../values/vo-005-decision-time.md)
- [C-004 · Commercial order](c-004-commercial-order.md)
