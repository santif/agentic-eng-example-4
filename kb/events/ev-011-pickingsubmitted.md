---
type: Domain Event
title: "PickingSubmitted"
description: "The assignee finished a complete revision."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-011"
x-spec-owner: "Fulfillment"
---
# EV-011 · PickingSubmitted

## Business fact

The assignee finished a complete revision. Check the whole snapshot independently of progress delivery order.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [C-012 · Submission](../concepts/c-012-submission.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
