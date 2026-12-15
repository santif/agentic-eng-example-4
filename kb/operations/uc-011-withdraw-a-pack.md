---
type: Use Case
title: "Withdraw a pack"
description: "Ask to withdraw a pending pack so another can be weighed."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-011"
x-spec-owner: "Fulfillment"
---
# UC-011 · Withdraw a pack

## Actor and inputs

The assigned picker selects a pack that still awaits the customer's decision.

## Successful path

Choose Withdraw request. The original pack stays fixed while Sales considers the request. Once Sales confirms withdrawal the picker can weigh another pack.

## Refusal and ordering

An item with no pending measurement, including one already awaiting withdrawal, cannot be withdrawn. A customer answer may have won first. At the deadline expiry wins. Follow the result shown before trying to replace the pack.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [CMD-017 · WithdrawPack](../commands/cmd-017-withdrawpack.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
