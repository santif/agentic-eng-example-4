---
type: Aggregate
title: "Commercial order"
description: "One order holds the customer's terms, weight decisions, reported items and final result."
tags: [sales, aggregates]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "AGG-003"
x-spec-owner: "Sales"
---
# AGG-003 · Commercial order

## Consistency boundary

An order belongs to one customer. Its agreed terms stay fixed while proposals, reported quantities and the estimate change. Each decision applies to a specific product and measurement attempt. A newer report cannot be displaced by an older one.

Sales checks a complete submission against that same order, including any pending decisions. The first confirmed total and outcome are final. A correction request preserves the agreement and leaves confirmation open for a newer submission.

## Related concepts

- [C-004 · Commercial order](../concepts/c-004-commercial-order.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [SM-002 · Commercial status](../states/sm-002-commercial-status.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [WF-007 · Open Weight Proposal](../workflows/wf-007-open-weight-proposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [WF-009 · Record Progress](../workflows/wf-009-record-progress.md)
- [WF-010 · Confirm Order](../workflows/wf-010-confirm-order.md)
