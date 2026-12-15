---
type: Domain Concept
title: "Preparation"
description: "The work of assembling the goods for one order."
tags: [fulfillment, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "C-008"
x-spec-owner: "Fulfillment"
---
# C-008 · Preparation

A preparation enters the queue without an assigned picker. The picker who takes the work can release it for another picker to continue. Packed items, omissions and outstanding decisions stay with the preparation.

When every product has been packed or omitted, the picker sends the result to Sales and waits. If Sales asks for a correction, the picker revisits the flagged item and sends the complete result again. Confirmation from Sales finishes the work and removes it from the queue.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [UC-002 · Claim preparation](../operations/uc-002-claim-preparation.md)
- [AGG-004 · Preparation](../aggregates/agg-004-preparation.md)
- [VO-006 · Order identity](../values/vo-006-order-identity.md)
- [C-004 · Commercial order](c-004-commercial-order.md)
- [C-009 · Assignment](c-009-assignment.md)
- [C-012 · Submission](c-012-submission.md)
