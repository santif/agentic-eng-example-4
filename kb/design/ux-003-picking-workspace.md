---
type: Interaction Design
title: "Picking workspace"
description: "Make order ownership, next physical packing steps and waiting states unmistakable on a tablet."
tags: [fulfillment, design]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:03:27Z" }
x-spec-id: "UX-003"
x-spec-owner: "Fulfillment"
---
# UX-003 · Picking workspace

## Interaction

Picking shows a summary and queue age for each active order. A picker can claim available work or confirm a takeover when offered. The assigned picker sees item details and a remaining count. An empty queue says All caught up.

- For an open item, record the actual quantity or open Omit item and confirm a reason such as Damaged.
- A request for extra weight shows the waiting quantity and a withdrawal option. A pending withdrawal hides that option. Other open items remain editable.
- An approved weight is fixed. Choose Pack approved weight or omit the item. Packed and omitted items show the result.
- Release work leaves progress for the next picker. Finish picking becomes available once all items are settled. Submitted work waits for confirmation. A correction flags the item to revisit.

## Recovery and accessibility

A refused quantity returns focus to the field. A draft on another editable item can survive a successful change. Another picker can see a takeover option after a long wait for confirmation, but a submitted task refuses the request.

## Review scenario

Use two picker sessions on a tablet. Claim with one, try 674 g for a 750 g request and check focus and feedback. Ask about 810 g and record another item while waiting. Release and reclaim the work. Confirm that the previous picker loses item details. Finish the order after resolving the waiting item.

## Related concepts

- [ADR-008 · Server-rendered workspaces](../decisions/adr-008-server-rendered-workspaces.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
