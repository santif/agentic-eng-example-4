---
type: Domain Concept
title: "Assignment"
description: "Exclusive authority to edit a preparation at a known version."
tags: [fulfillment, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "C-009"
x-spec-owner: "Fulfillment"
---
# C-009 · Assignment

Authority belongs to a picker subject. Each accepted edit and matching decision advances the task version. Only deliberate takeover after the idle threshold transfers ownership. Stale versions cannot write even if a picker later regains ownership.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
