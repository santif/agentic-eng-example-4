---
type: Command
title: "StartPreparation"
description: "An accepted order supplies its identity and frozen commercial lines."
tags: [fulfillment, commands]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "CMD-011"
x-spec-owner: "Fulfillment"
---
# CMD-011 · StartPreparation

## Intent and authority

An accepted order supplies its identity and frozen commercial lines.

## Admission

Require a customer, order ID and at least one named line with a positive price, whole positive quantity and unit. Only weighed lines allow advance consent. Reject a malformed envelope before any task write. Deduplicate by subscription and incoming event identity. Translate the payload into a local command.

## Related concepts

- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
