---
type: Command
title: "StartPreparation"
description: "Sales asks Fulfillment to prepare the goods for one order."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:08:40Z" }
x-spec-id: "CMD-011"
x-spec-owner: "Fulfillment"
---
# CMD-011 · StartPreparation

## Intent and authority

The Fulfillment subscriber translates an accepted order placement into a request to start work. A picker cannot create a preparation directly.

## Target and inputs

The order reference identifies the preparation. Each product has its agreed name, unit, price, requested quantity and permission for additional weight. The line list must contain at least one product. Only a weighed line can carry permission. The incoming message identifies the customer for delivery purposes. The preparation contains no customer account.

## Admission and retries

Redelivery of an applied event stops at the inbox. A different event for an existing order reaches the workflow, which preserves the original preparation.

## Related concepts

- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
