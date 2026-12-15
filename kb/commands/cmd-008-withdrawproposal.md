---
type: Command
title: "WithdrawProposal"
description: "A withdrawal request identifies the frozen measurement."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-008"
x-spec-owner: "Sales"
---
# CMD-008 · WithdrawProposal

## Intent and authority

A withdrawal request identifies the frozen measurement.

## Admission

Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-008 · Withdraw Proposal](../workflows/wf-008-withdraw-proposal.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [VO-004 · Proposal identity](../values/vo-004-proposal-identity.md)
