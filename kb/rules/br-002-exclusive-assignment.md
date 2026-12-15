---
type: Business Rule
title: "Exclusive assignment"
description: "Only the current assignee can record or release work on the current version of an editable preparation."
tags: [fulfillment, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "BR-002"
x-spec-owner: "Fulfillment"
---
# BR-002 · Exclusive assignment

A preparation must exist, be open for work or correction and match the version the picker saw. The first successful claim takes unassigned work. The assignee can release it. Another picker can take it over explicitly after at least 15 minutes of counted inactivity. Time alone never transfers work.

Each accepted picker action starts a fresh interval. While any item awaits an answer or a withdrawal result, the inactivity clock pauses. Release and reassignment preserve work and pending decisions.

## Example

If two decisions are pending for the same minute, that minute is excluded once. An accepted action on another item restarts the interval, still paused if a wait remains.

# Examples
Unpaused idle milliseconds on an assigned open task.

| Input | Result |
| --- | --- |
| 899999 | denied |
| 900000 | eligible |
| 900001 | eligible |

## Related concepts

- [AC-002 · Takeover eligibility](../computations/ac-002-takeover-eligibility.md)
- [C-008 · Preparation](../concepts/c-008-preparation.md)
- [C-009 · Assignment](../concepts/c-009-assignment.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [R-001 · Admit a preparation](../reactions/r-001-admit-a-preparation.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [UC-009 · Change assignment](../operations/uc-009-change-assignment.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [QRY-006 · ListPreparations](../queries/qry-006-listpreparations.md)
