---
type: Use Case
title: "Claim preparation"
description: "Take responsibility for an available preparation."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:50:40Z" }
x-spec-id: "UC-002"
x-spec-owner: "Fulfillment"
---
# UC-002 · Claim preparation

## Actor and inputs

A picker selects an available order in the queue using the current view of that work.

## Successful path

Claim the order to see the items, including any work already done. A picker returning to an assigned order can continue without claiming it again.

## Refusal and ordering

A missing task is refused first. A submitted, closed or changed task requires a fresh view. Otherwise the first valid claimant wins. Other pickers see the summary.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [C-008 · Preparation](../concepts/c-008-preparation.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [CMD-012 · ClaimPreparation](../commands/cmd-012-claimpreparation.md)
- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [QRY-006 · ListPreparations](../queries/qry-006-listpreparations.md)
