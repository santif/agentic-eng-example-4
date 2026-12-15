---
type: Workflow
title: "Record Pack"
description: "Record an acceptable pack or set aside a heavier pack for the customer's decision."
tags: [fulfillment, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "WF-015"
x-spec-owner: "Fulfillment"
---
# WF-015 · Record Pack

## Trigger and state

The assigned picker reports a positive quantity. The [retry check](../rules/br-009-idempotent-intent.md) runs first. A matching accepted `measure` request returns its acknowledgment, even with a now-stale version. Changed input under that key fails with `key_reused`. Only a new request continues. Fulfillment uses the current preparation, the item, the agreed terms and the decision time.

## Process

1. Check existence (`not_found`), editable phase and version (`stale_task`), current assignment (`not_assigned`) and product membership (`missing_line`) in that order.
2. Refuse a settled item as `line_settled` and an item awaiting an answer or withdrawal as `waiting`. For an approved pack refuse a different quantity as `wrong_pack`.
3. Require a whole quantity from 1 through 1,000,000. The domain refusal is `invalid_quantity`. Malformed external quantities can already fail at request decoding.
4. For the exact approved weight, keep the attempt and settle it. For a fresh attempt, check the requested piece count (`too_many`) or the 90% weight floor (`too_light`). Increase the measurement version on acceptance.
5. If the weight exceeds the authorized allowance, freeze it and record `ExcessWeightMeasured`. Otherwise record the pack with an empty reason and produce `LineChanged`.

## Result

Return the preparation to open work. Advance its version and restart inactivity, paused while any item waits. Record `AssignmentChanged`. A refusal preserves the previous state.

For 750 g with the extra allowance, 787 g settles immediately. With 788 g the picker waits for Sales and can work on other items. An approval still requires the picker to record 788 g or omit the item.

## Related concepts

- [CMD-015 · RecordPack](../commands/cmd-015-recordpack.md)
- [UC-010 · Record a pack](../operations/uc-010-record-a-pack.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [VO-002 · Weight](../values/vo-002-weight.md)
- [VO-003 · Piece count](../values/vo-003-piece-count.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
