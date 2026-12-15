---
type: Query
title: "GetProposal"
description: "Return the deadline and resolution for one proposal key to the technical observer."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "QRY-004"
x-spec-owner: "Sales"
---
# QRY-004 · GetProposal

## Scope and result

Return the deadline and resolution for one proposal key to the technical observer. A missing version yields no result.

## Consistency

Read only the matching order, line and measurement version. This internal query supplies the observer before and after its wait. A missing or resolved proposal requires no further wait.

## Related concepts

- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
