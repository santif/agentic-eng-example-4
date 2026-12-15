---
type: Reaction
title: "Deliver a published fact"
description: "A relay sends committed facts and each subscriber handles repeats and failures independently."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:12:53Z" }
x-spec-id: "R-010"
x-spec-owner: "Shared"
---
# R-010 · Deliver a published fact

## Trigger and publication

Each area stores a message in its outbox with the change that produced it. The relay claims an available unpublished message in sequence order with a five-second lease. It publishes to the source's subject using the event ID as the broker message ID. After the broker confirms, the relay marks the publication sent under the same lease.

A crash between publication and marking can cause another send. Concurrent claims and retries can change arrival order. A business subscriber records the event ID for that consumer with its effects. A repeated ID has no second effect. An ignored event can still be acknowledged. A failed transaction leaves the ID available for retry.

## Delivery failures

The subscriber checks that the envelope decodes and the subject matches its source. Otherwise it stores the original bytes and stream sequence for that subscriber before acknowledging the delivery. A decoded message still needs to pass runtime checks for ownership, format, identifiers and values. A zero measurement version fails even if the message passes the schema. In the other direction, the declared schema excludes extra properties that the typed event decoder can discard.

On a handling error the subscriber requests redelivery after one second while the delivery count is below five. On the fifth or later delivery it stores the failed envelope before acknowledging. Other subscriptions continue independently.

## Consequences

Sales can refuse a missing order or line (`missing_order`, `missing_line`), an unsuitable measurement (`invalid_measurement`), an invalid progress report (`invalid_pack`) or extra submitted items (`unexpected_line`). Fulfillment can also report `missing_order` or `missing_line`, for example if a result reaches it before the preparation exists. These failures can leave either area waiting for a result. A correction request for a missing or invalid submitted item is a successful business response. Operators use the worker log to identify a stored failure for [targeted retry](../operations/uc-016-recover-a-delivery.md).

## Related concepts

- [QRY-007 · Inspect delivery](../queries/qry-007-inspect-delivery.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [R-002 · Open or withdraw a proposal](r-002-open-or-withdraw-a-proposal.md)
- [R-004 · Validate progress and submission](r-004-validate-progress-and-submission.md)
- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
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
- [R-001 · Admit a preparation](r-001-admit-a-preparation.md)
- [R-003 · Apply a decision](r-003-apply-a-decision.md)
- [R-005 · Apply commercial confirmation](r-005-apply-commercial-confirmation.md)
- [R-006 · Observe consent](r-006-observe-consent.md)
- [R-008 · Refresh authorized views](r-008-refresh-authorized-views.md)
