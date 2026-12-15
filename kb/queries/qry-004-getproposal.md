---
type: Query
title: "GetProposal"
description: "The consent observer reads the deadline and outcome of one opened proposal."
tags: [sales, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "QRY-004"
x-spec-owner: "Sales"
---
# QRY-004 · GetProposal

## Scope and result

This is an internal query with no browser or API entry. Its only reader is the consent observer of [Observe consent](../reactions/r-006-observe-consent.md), an optional technical process that waits alongside one proposal. No customer, merchant or picker can call it.

The reader supplies the [Proposal identity](../values/vo-004-proposal-identity.md): order, line and measurement version. The result is the proposal’s deadline in milliseconds and its outcome, which is blank while the proposal is pending.

There is no result when the order, line or version is unknown. There is also no result for a withdrawal that reached Sales before its measurement, because that record was never opened and has no deadline. The query returns no weight, price or customer.

## Consistency

The query reads committed data for exactly that order, line and version and changes nothing. The answer can be out of date immediately, because an answer, a withdrawal or the deadline sweep may settle the proposal a moment later.

The observer reads once before it waits, to skip the wait when the proposal is missing or already settled. After the wait it requests an expiry check and reads again, only to report the outcome that Sales recorded. The query never decides anything. [Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md) explains why the observer exists beside the scheduled sweep.

## Related concepts

- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
