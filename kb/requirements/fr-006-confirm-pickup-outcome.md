---
type: Functional Requirement
title: "Confirm pickup outcome"
description: "Sales verifies the completed preparation against agreed terms and confirms one final pickup result and amount."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-006"
x-spec-owner: "Sales"
---
# FR-006 · Confirm pickup outcome

## Required behavior

Sales checks the complete preparation against the agreed terms and confirms a single result for the customer.

## Acceptance

- A missing, invalid or undecided requested item can send the preparation back for correction. The customer sees a delay. The picker corrects the flagged item and submits a new complete result.
- The final amount sums the individually rounded amounts for what the store supplies. The customer can see the result for each item, including any reason for omission.
- If any quantity is supplied the order is ready for pickup. If all quantities are zero the order is unfulfilled with a zero total. Confirmation ends the preparation and later reports cannot change the result.

## Example

If the grapes are omitted, the $2.00 avocado alone makes the order ready for pickup at $2.00. If the avocado is missing too, the customer sees Unfulfilled and $0.00.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
