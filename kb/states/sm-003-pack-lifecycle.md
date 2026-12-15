---
type: State Machine
title: "Pack lifecycle"
description: "Available becomes settled for a suitable amount or omission, or awaits an answer for an excess."
tags: [fulfillment, states]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "SM-003"
x-spec-owner: "Fulfillment"
---
# SM-003 · Pack lifecycle

## Transitions

Available becomes settled for a suitable amount or omission, or awaits an answer for an excess. A pending withdrawal still accepts the first valid resolution. Approval reserves the exact weight. Withdrawal makes the line available. Decline or expiry settles an omission. Correction archives the previous pack.

## Related concepts

- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-010 · Measurement](../concepts/c-010-measurement.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
