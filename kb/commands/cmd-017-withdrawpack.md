---
type: Command
title: "WithdrawPack"
description: "Assigned picker identifies the pending line on the current preparation version."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-017"
x-spec-owner: "Fulfillment"
---
# CMD-017 · WithdrawPack

## Intent and authority

Assigned picker identifies the pending line on the current preparation version.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
