---
type: Use Case
title: "Claim preparation"
description: "Picker · Claim preparation."
tags: [fulfillment, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-002"
x-spec-owner: "Fulfillment"
---
# UC-002 · Claim preparation

## Actor and inputs

Picker. Unclaimed open preparation, order reference and visible task version.

## Successful path

The first valid claimant becomes the sole assignee. Others retain a summary. A returning assignee can resume without a second claim.

## Refusal and ordering

Check not_found, stale_task and then already_claimed. Never reveal the assigned work to a competing claimant.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [C-008 · Preparation](../concepts/c-008-preparation.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [CMD-012 · ClaimPreparation](../commands/cmd-012-claimpreparation.md)
- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [QRY-006 · ListPreparations](../queries/qry-006-listpreparations.md)
