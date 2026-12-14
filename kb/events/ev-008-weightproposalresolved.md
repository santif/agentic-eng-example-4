---
type: Integration Event
title: "WeightProposalResolved"
description: "A measurement received its terminal decision."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "EV-008"
x-spec-owner: "Sales"
x-spec-event: "WeightProposalResolved"
x-spec-subject: "shop.sales"
---
# EV-008 · WeightProposalResolved

## Business fact

A measurement received its terminal decision. Apply the matching approval, decline, withdrawal or expiry. Signal only the corresponding observer.

## Contract

Version 1 on shop.sales. Payload fields after kind are ‘order’, ‘line’, ‘version’, ‘customer’, ‘outcome’. The envelope carries identity, source revision, occurrence time, correlation and cause. Deduplicate by consumer and event ID. Revalidate current authorization before displaying any change.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-006 · Observe consent](../reactions/r-006-observe-consent.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-003 · Answer proposal](../operations/uc-003-answer-proposal.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
