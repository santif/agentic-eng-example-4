---
type: Functional Requirement
title: "Supply actual quantities"
description: "An assigned picker can record a suitable pack, request approval for extra weight or record an explained omission."
tags: [fulfillment, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-004"
x-spec-owner: "Fulfillment"
---
# FR-004 · Supply actual quantities

## Required behavior

The assigned picker records the actual quantity supplied for each product or explains why it is missing.

## Acceptance

- A piece count can fall short of the request but cannot exceed it. For a weighed item, the minimum is 90% of the requested grams.
- A heavier pack above the customer's allowance waits for a decision. The picker can still work on other items.
- After approval the picker must record that exact pack or explain an omission. A decline or expiry automatically records the omission when the result reaches Fulfillment.
- An omission needs a nonblank reason. Every item must have a recorded result before submission.

## Example

For a 750 g request, 674 g is too little. A picker can record 675 g immediately. With no extra allowance, 751 g requires a decision.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [UX-003 · Picking workspace](../design/ux-003-picking-workspace.md)
