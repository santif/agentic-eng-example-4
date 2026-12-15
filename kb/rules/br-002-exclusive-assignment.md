---
type: Business Rule
title: "Exclusive assignment"
description: "The current version and assignee authorize a picker action."
tags: [fulfillment, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "BR-002"
x-spec-owner: "Fulfillment"
---
# BR-002 · Exclusive assignment

Check existence, final or submitted state and task version before assignment. Claim only unassigned work. Release only your own work. Another picker may explicitly take over after 900,000 idle milliseconds. Subtract the union of pending waits since the last accepted picker action. Preserve outstanding and completed lines.

## Example

Two pending answers overlapping for one minute pause the clock once for that minute. An accepted edit starts a fresh idle interval.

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
