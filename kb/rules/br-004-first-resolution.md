---
type: Business Rule
title: "First resolution"
description: "The first valid resolution settles a specific weight proposal once."
tags: [sales, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:48:47Z" }
x-spec-id: "BR-004"
x-spec-owner: "Sales"
---
# BR-004 · First resolution

One decision applies to one order, product and measurement attempt. The ten minutes start when Sales opens the proposal. Sales checks the time when it has exclusive access to decide on the order. Before the deadline the first valid answer or withdrawal wins. At the deadline or later, expiry wins even if the customer chose approval or the picker requested withdrawal.

Decline and expiry omit the item. A successful withdrawal allows another attempt. If withdrawal reaches Sales before the measurement, Sales records it so the delayed measurement cannot open a proposal.

## Example

A decision taken one millisecond before the deadline stands. Clicking before the deadline is insufficient if Sales can only decide at the deadline. A delayed expiry check never extends the window.

# Examples
Milliseconds from opening until an approval.

| Input | Result |
| --- | --- |
| 599999 | Approved |
| 600000 | Expired |
| 600001 | Expired |

## Related concepts

- [AC-001 · Consent deadline](../computations/ac-001-consent-deadline.md)
- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [UC-003 · Answer proposal](../operations/uc-003-answer-proposal.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [SM-001 · Proposal lifecycle](../states/sm-001-proposal-lifecycle.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
- [VO-005 · Decision time](../values/vo-005-decision-time.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
