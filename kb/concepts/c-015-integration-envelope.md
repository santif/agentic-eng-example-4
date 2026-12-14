---
type: Domain Concept
title: "Integration envelope"
description: "A versioned fact that can arrive more than once."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "C-015"
x-spec-owner: "Shared"
---
# C-015 · Integration envelope

A stable event ID identifies a publication. Source and revision identify the committed change. Correlation follows the original operation and cause points to the preceding event. Multiple facts may share one revision. Deduplicate by event ID per consumer.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [EV-001 · OfferChanged](../events/ev-001-offerchanged.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [EV-003 · OrderPlaced](../events/ev-003-orderplaced.md)
- [EV-004 · AssignmentChanged](../events/ev-004-assignmentchanged.md)
- [EV-005 · ExcessWeightMeasured](../events/ev-005-excessweightmeasured.md)
- [EV-006 · WithdrawalRequested](../events/ev-006-withdrawalrequested.md)
- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [EV-009 · LineChanged](../events/ev-009-linechanged.md)
- [EV-010 · ProgressChanged](../events/ev-010-progresschanged.md)
- [EV-011 · PickingSubmitted](../events/ev-011-pickingsubmitted.md)
- [EV-012 · PickingCorrectionRequested](../events/ev-012-pickingcorrectionrequested.md)
- [EV-013 · OrderReadyForPickup](../events/ev-013-orderreadyforpickup.md)
- [EV-014 · OrderUnfulfilled](../events/ev-014-orderunfulfilled.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
