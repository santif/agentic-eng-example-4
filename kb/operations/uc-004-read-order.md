---
type: Use Case
title: "Read order"
description: "Customer · Read order."
tags: [sales, operations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "UC-004"
x-spec-owner: "Sales"
---
# UC-004 · Read order

## Actor and inputs

Customer. Authenticated owner opens order history on any device.

## Successful path

Return newest first with current estimates, latest decision per line and final outcome. The API also carries proposal history. Distinguish pending, preparing, unfulfilled and ready. An approved weight changes the estimate immediately. Declined and expired lines contribute zero. A recorded pack or omission supersedes that estimate. Only a confirmed submission produces a final amount.

## Refusal and ordering

Exclude other accounts. Reauthenticate on loss of authority. Reconcile on re-entry even if live updates were missed.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [C-005 · Estimate](../concepts/c-005-estimate.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
- [FR-008 · Authorize limited excess](../requirements/fr-008-authorize-limited-excess.md)
- [QRY-003 · ListMyOrders](../queries/qry-003-listmyorders.md)
