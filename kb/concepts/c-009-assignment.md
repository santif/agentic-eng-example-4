---
type: Domain Concept
title: "Assignment"
description: "One picker's responsibility for a preparation."
tags: [fulfillment, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:12:53Z" }
x-spec-id: "C-009"
x-spec-owner: "Fulfillment"
---
# C-009 · Assignment

Only the assigned picker can see the items and record work. While the work is open for picking or correction, the assignee can release it or another picker can take over after enough inactive time. Waiting for a weight decision pauses that time.

An earlier view of the work can become outdated when a picker acts or a decision arrives. Even if the same picker later takes the work again, that earlier view cannot be used to change it.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [C-008 · Preparation](c-008-preparation.md)
