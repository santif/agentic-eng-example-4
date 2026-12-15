---
type: Query
title: "ListDueProposals"
description: "Return at most 64 candidates ordered by deadline and order reference."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "QRY-005"
x-spec-owner: "Sales"
---
# QRY-005 · ListDueProposals

## Scope and result

Return at most 64 candidates ordered by deadline and order reference. Each candidate needs a separate serialized check.

## Consistency

The indexed lookup uses database time. Ordering merely selects work for this pass. A receipt, timeout or withdrawal can commit before the candidate is checked again. Only the expiry command can settle a due candidate.

## Related concepts

- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
