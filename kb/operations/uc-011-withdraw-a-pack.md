---
type: Use Case
title: "Withdraw a pack"
description: "Picker · Withdraw a pack."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-011"
x-spec-owner: "Fulfillment"
---
# UC-011 · Withdraw a pack

## Actor and inputs

Picker. Assigned preparation and a pending measurement without a prior withdrawal request.

## Successful path

Request cancellation of the frozen version. Keep it frozen until Sales answers. Only a withdrawn resolution permits another measurement.

## Refusal and ordering

Refuse not_waiting when approved, already withdrawing or not frozen. Approval may have won before withdrawal reaches Sales.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [CMD-017 · WithdrawPack](../commands/cmd-017-withdrawpack.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
