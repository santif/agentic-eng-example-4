---
type: Command
title: "PlaceOrder"
description: "Customer selects the current basket version and optional advance permission."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-004"
x-spec-owner: "Sales"
---
# CMD-004 · PlaceOrder

## Intent and authority

Customer selects the current basket version and optional advance permission.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
