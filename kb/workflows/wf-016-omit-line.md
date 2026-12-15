---
type: Workflow
title: "Omit Line"
description: "Record an explained omission for an available item or an approved pack."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "WF-016"
x-spec-owner: "Fulfillment"
---
# WF-016 · Omit Line

## Trigger and state

The assigned picker reports zero for an item and gives a reason. Omissions and positive packs use the same `measure` action. The [retry check](../rules/br-009-idempotent-intent.md) returns the saved acknowledgment for a matching accepted request. Reusing the key of an accepted 810 g measurement for an omission fails with `key_reused` before the item is checked. Only a new request continues.

## Process

1. Check existence (`not_found`), editable phase and version (`stale_task`), assignment (`not_assigned`) and product membership (`missing_line`) in that order.
2. Refuse a settled item as `line_settled` and an item awaiting an answer or withdrawal as `waiting`.
3. Require nonblank text of at most 128 UTF-8 bytes. Otherwise return `reason_required`. A refusal preserves the item.
4. For an available item, start the next measurement version. For an approved pack, keep its version. Record zero and the supplied reason. Produce `LineChanged` and return the preparation to open work.
5. Advance the preparation version, restart inactivity and pause it if another wait remains. Record `AssignmentChanged`.

For example, a picker can omit a damaged pack even after approval. Sales receives the reason and zero quantity in the progress report.

## Related concepts

- [CMD-016 · OmitLine](../commands/cmd-016-omitline.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [C-011 · Omission](../concepts/c-011-omission.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
