---
type: Reaction
title: "Refresh authorized views"
description: "Triggered by Committed integration event."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "R-008"
x-spec-owner: "Shared"
---
# R-008 · Refresh authorized views

## Trigger

Committed integration event.

## Effect

Use audience and login state to publish a minimal revision hint. Expose a separate counter for each source within a single login. The browser retrieves current authorized state over HTTP. Refresh on reconnect and on a timer while a decision is pending.

## Delays and duplicates

Coalesce duplicate hints. Ignore stale revisions. Missing a broadcast cannot change a commercial result.

## Related concepts

- [ADR-007 · Session-bound live updates](../decisions/adr-007-session-bound-live-updates.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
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
- [FR-009 · Recover live views](../requirements/fr-009-recover-live-views.md)
- [QA-001 · Live convergence](../quality/qa-001-live-convergence.md)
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
