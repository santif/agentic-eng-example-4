---
type: Command
title: "EditOffer"
description: "Merchant supplies an offer reference, version, name, unit, price and visibility."
tags: [sales, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-001"
x-spec-owner: "Sales"
---
# CMD-001 · EditOffer

## Intent and authority

Merchant supplies an offer reference, version, name, unit, price and visibility.

## Admission

Use the authenticated subject and scope the idempotency key to actor and operation. A different payload cannot reuse the key.

## Related concepts

- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
