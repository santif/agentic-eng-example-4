---
type: Functional Requirement
title: "Confirm pickup outcome"
description: "Sales determines readiness and the exact final amount."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "FR-006"
x-spec-owner: "Sales"
---
# FR-006 · Confirm pickup outcome

## Required behavior

Sales determines readiness and the exact final amount.

## Acceptance

Check a complete revision against commercial terms. Correct an unsupported pack. A valid revision produces a final amount once. An empty supply is unfulfilled. A returning customer can retrieve the outcome.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [R-004 · Validate progress and submission](../reactions/r-004-validate-progress-and-submission.md)
- [R-005 · Apply commercial confirmation](../reactions/r-005-apply-commercial-confirmation.md)
- [UC-004 · Read order](../operations/uc-004-read-order.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
