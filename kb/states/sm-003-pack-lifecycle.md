---
type: State Machine
title: "Pack lifecycle"
description: "Each item moves from available to packed or omitted, sometimes through a weight decision."
tags: [fulfillment, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "SM-003"
x-spec-owner: "Fulfillment"
---
# SM-003 · Pack lifecycle

## Transitions

| Current state | Trigger | Next state |
| --- | --- | --- |
| Available | Suitable quantity or explained omission | Settled |
| Available | Weight above the authorized limit | Awaiting an answer for this weight |
| Awaiting an answer | Picker asks to withdraw | Withdrawing, with the same weight frozen |
| Awaiting an answer or withdrawing | Matching approval | Approved for that exact weight |
| Awaiting an answer or withdrawing | Matching decline or expiry | Settled as omitted with the outcome as reason |
| Awaiting an answer or withdrawing | Matching withdrawal | Available for a new attempt |
| Approved | Picker records the exact weight or explains an omission | Settled |
| Settled | Sales requests correction of this item in the outstanding submission | Available, with the old result retained in history |

Only the pending measurement can receive a decision. A picker cannot edit a settled result. A new attempt from Available advances the measurement version. Recording an approved pack keeps its version.

## Related concepts

- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
