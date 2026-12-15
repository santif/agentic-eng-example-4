---
type: Domain Concept
title: "Measurement"
description: "The actual number of pieces or whole grams a picker proposes to supply for one product."
tags: [fulfillment, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:47:47Z" }
x-spec-id: "C-010"
x-spec-owner: "Fulfillment"
---
# C-010 · Measurement

Each measurement belongs to a particular attempt. A pack that needs the customer's permission stays at that weight until the decision arrives. The picker can then record the approved pack or explain why it cannot be supplied.

After a confirmed withdrawal, weighing a replacement starts a new attempt. Permission for the earlier pack never carries over.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
