---
type: Use Case
title: "Read order"
description: "See the current estimate, pending choices and confirmed amount for an order."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "UC-004"
x-spec-owner: "Sales"
---
# UC-004 · Read order

## Actor and inputs

A customer opens Orders under the same account, including from another device.

## Successful path

Read orders newest first. The four order labels are `Preparing`, `Delayed · checking packed items`, `Ready for pickup` and `Unfulfilled`. A pending decision belongs to an item. A pending choice shows the particular pack, deadline, price difference and estimated totals for accepting or omitting it. An accepted weight affects the estimate immediately. A reported pack or omission takes precedence. While Sales checks a correction, the order shows a delay. Confirmation shows the final amount and either readiness for pickup or an unfulfilled order.

## Refusal and ordering

Only the customer's own orders appear. Return to the page to read current information after a missed update. Sign in again if access has ended.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-005 · Estimate](../concepts/c-005-estimate.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
- [SM-002 · Commercial status](../states/sm-002-commercial-status.md)
