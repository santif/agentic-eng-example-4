---
type: Domain Concept
title: "Commercial order"
description: "The customer's agreement with the store and the result of preparing it."
tags: [sales, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:06:26Z" }
x-spec-id: "C-004"
x-spec-owner: "Sales"
---
# C-004 · Commercial order

An order records what one customer agreed to buy. The same order reference connects that agreement to the work of preparing the goods. The customer can have several weight decisions to make while the order is being prepared. If Sales asks for a correction, the customer sees a delay while the store checks the items.

Once Sales confirms the result, an order with any goods packed is ready for pickup. For example, if a customer orders grapes and an avocado and only the avocado is available, the customer can still collect it. If every item is omitted, the order is unfulfilled and the total is zero. The result is final.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [AGG-003 · Commercial order](../aggregates/agg-003-commercial-order.md)
- [VO-006 · Order identity](../values/vo-006-order-identity.md)
- [C-008 · Preparation](c-008-preparation.md)
- [C-006 · Weight proposal](c-006-weight-proposal.md)
- [C-003 · Agreed terms](c-003-agreed-terms.md)
- [C-007 · Receipt](c-007-receipt.md)
