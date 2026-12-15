---
type: Domain Concept
title: "Integration envelope"
description: "The information that travels with a published fact so a recipient can identify and interpret it."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "C-015"
x-spec-owner: "Shared"
---
# C-015 · Integration envelope

The envelope identifies the message format, publisher, publication, source revision and time of the change. The supported contract is version 1. A different format or a source that does not own the event fails validation. Correlation connects a chain of work to its origin. For work triggered by another event, the cause identifies that preceding publication.

Several facts can share a source revision. A redelivery retains its own event ID. Each business consumer uses that ID to recognize work already committed. A measurement version identifies a particular pack. A live update uses a separate sequence scoped to the login and source.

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
- [IE-001 · OfferChanged v1](../integration-events/ie-001-offerchanged-v1.md)
- [IE-002 · BasketChanged v1](../integration-events/ie-002-basketchanged-v1.md)
- [IE-003 · OrderPlaced v1](../integration-events/ie-003-orderplaced-v1.md)
- [IE-004 · AssignmentChanged v1](../integration-events/ie-004-assignmentchanged-v1.md)
- [IE-005 · ExcessWeightMeasured v1](../integration-events/ie-005-excessweightmeasured-v1.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [IE-007 · WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [IE-009 · LineChanged v1](../integration-events/ie-009-linechanged-v1.md)
- [IE-010 · ProgressChanged v1](../integration-events/ie-010-progresschanged-v1.md)
- [IE-011 · PickingSubmitted v1](../integration-events/ie-011-pickingsubmitted-v1.md)
- [IE-012 · PickingCorrectionRequested v1](../integration-events/ie-012-pickingcorrectionrequested-v1.md)
- [IE-013 · OrderReadyForPickup v1](../integration-events/ie-013-orderreadyforpickup-v1.md)
- [IE-014 · OrderUnfulfilled v1](../integration-events/ie-014-orderunfulfilled-v1.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
