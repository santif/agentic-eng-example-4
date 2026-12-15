---
type: Interaction Design
title: "Consent and receipt"
description: "Make the cost of approving, declining or ignoring a heavier pack unmistakable inside the order view, through confirmation."
tags: [sales, design]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:12:53Z" }
x-spec-id: "UX-004"
x-spec-owner: "Sales"
---
# UX-004 · Consent and receipt

## Interaction

Orders lists the customer's orders newest first with a short reference, status and current amount. A weighed line with advance permission shows its authorized maximum. A heavier pack that needs an answer shows the weight, line price, extra cost and estimated totals for both choices.

Choose Approve or Decline while time remains. The estimate reflects the answer before the picker finishes. The item shows its latest proposal and the outcome once resolved. A final receipt shows what was supplied, reasons for omissions and the total.

## Recovery and accessibility

At zero the countdown shows Checking expiry and the answer buttons are disabled while the page waits for the result. The store decides whether the answer was in time. Reopening Orders after a disconnect shows the latest result. An empty history links back to the market. A lost login gives a way to sign in again.

## Review scenario

For 750 g of grapes and a $2.00 avocado, compare $5.65 for an 810 g pack with $2.00 for omitting it. Explain the $0.27 increase before approving. Repeat with a decline and an expiry, then check the amount and reason on the receipt. Try the controls with a keyboard and a screen reader.

## Related concepts

- [ADR-008 · Server-rendered workspaces](../decisions/adr-008-server-rendered-workspaces.md)
- [FR-005 · Decide an excess](../requirements/fr-005-decide-an-excess.md)
- [FR-006 · Confirm pickup outcome](../requirements/fr-006-confirm-pickup-outcome.md)
- [FR-009 · Recover live views](../requirements/fr-009-recover-live-views.md)
- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
