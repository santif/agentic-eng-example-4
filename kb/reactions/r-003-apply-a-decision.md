---
type: Reaction
title: "Apply a decision"
description: "Triggered by WeightProposalResolved."
tags: [fulfillment, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "R-003"
x-spec-owner: "Fulfillment"
---
# R-003 · Apply a decision

## Trigger

WeightProposalResolved.

## Effect

Match product and frozen measurement version. Approval unlocks only that pack. Withdrawal releases it. Decline and expiry record a zero line with the corresponding reason. Refresh assignment and pause accounting.

## Delays and duplicates

Ignore a mismatched or already applied decision. A late result cannot unlock a replacement.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
