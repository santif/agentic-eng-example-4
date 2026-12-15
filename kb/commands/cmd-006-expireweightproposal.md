---
type: Command
title: "ExpireWeightProposal"
description: "The deadline sweep, a manual catch-up or the consent observer asks Sales to expire one proposal whose deadline has passed."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:02:06Z" }
x-spec-id: "CMD-006"
x-spec-owner: "Sales"
---
# CMD-006 · ExpireWeightProposal

## Intent and authority

This request asks Sales to settle one pending weight proposal as expired. No person sends it and it has no browser or API entry. It reaches Sales from three places inside the system:

- the deadline sweep, which runs every second and sends one request for each proposal on its due list
- the operator’s catch-up command `sales:expire-proposals`, which drains the same due list in batches
- the consent observer, when that optional mode is on, for the one proposal it watches

| Input | Meaning |
| --- | --- |
| `order` | The order reference. |
| `line` | The product reference of the order line. |
| `version` | The measurement version that identifies the proposal on that line. |

An operator cannot name a single proposal. The catch-up command expires whatever is due.

## Admission

The request carries no actor, no idempotency key and no time. Sales keeps no record of having received it. Each invocation locks the order and checks the stored deadline against the database clock again, as [Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md) describes. A repeated, concurrent or early request is therefore harmless, and a request for an unknown order succeeds without effect. The caller learns only that the check ran. It reads the proposal afterwards if it needs the outcome.

## Related concepts

- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
