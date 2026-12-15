---
type: Query
title: "ListPreparations"
description: "Pickers see the active queue. Only the assigned picker sees the items and remaining work."
tags: [fulfillment, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:08:40Z" }
x-spec-id: "QRY-006"
x-spec-owner: "Fulfillment"
---
# QRY-006 · ListPreparations

## Scope and result

The picking workspace lists open, submitted and reopened preparations by creation time, then by order reference. Confirmed work leaves the queue. Every picker sees the reference, creation time, preparation version and item count. The summary distinguishes available work, the picker's own work and other assignments. Released work shows progress if an item has left its initial state.

Only the assignee sees the number of unsettled items and the products in reference order. Details include agreed terms, the measurement version, any waiting or approved weight, withdrawal status and the packed result or omission reason. A correction identifies the item to revisit. An approved pack still counts as remaining until the picker records it or omits it. Customer and other picker identities stay hidden.

## Consistency

The queue and visible details come from one read snapshot. The takeover hint uses assignment, the pause and counted inactivity at the supplied time. It can be true after fifteen minutes even while a submitted preparation is waiting for Sales. The view hides takeover for the assignee. A different picker can see the option on submitted work, but attempting it returns `stale_task`. Every new command checks the current phase, version and authority again.

## Related concepts

- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
