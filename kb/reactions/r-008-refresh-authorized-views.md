---
type: Reaction
title: "Refresh authorized views"
description: "Published events prompt authorized browser sessions to refresh their views."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:15:04Z" }
x-spec-id: "R-008"
x-spec-owner: "Shared"
---
# R-008 · Refresh authorized views

## Trigger

Every message on `shop.sales` and `shop.fulfillment` arrives on the `live` subscription.

## Who gets a hint

| Events | Sessions that receive a hint |
| --- | --- |
| OfferChanged | every merchant or customer session |
| OrderPlaced, WeightProposalResolved, OrderReadyForPickup, OrderUnfulfilled | every picker session and the order's customer |
| BasketChanged, WeightProposalOpened, ProgressChanged | the order's or basket's customer only |
| AssignmentChanged, ExcessWeightMeasured, WithdrawalRequested, LineChanged, PickingSubmitted, PickingCorrectionRequested | every picker session |

Only active logins count. A login must still exist within its idle lifetime, have a successful check less than 60 seconds old, be unrevoked and be less than 8 hours old ([BR-006](../rules/br-006-visibility.md), [ADR-007](../decisions/adr-007-session-bound-live-updates.md)).

## Effect

For each eligible session, the app compares the event's source revision with the last revision that session received from the same source:

- **Older:** no hint is sent.
- **Equal:** the same hint is sent again. This happens when one commit produced several events.
- **Newer:** the session's own counter for that source moves forward.

The hint carries only the source and that session's counter, on the session's private channel. It carries no business data. The browser ignores a hint it has already seen for that source. Otherwise it reloads the page over HTTP, which applies current authorization. Only one reload runs at a time, and hints that arrive during it lead to one more reload.

## Missed hints

Hints are only a speed-up. The browser also reloads when it joins its channel, loses or regains a connection, regains focus or visibility, or when someone presses Sync. It also reloads on a timer: every 5 seconds while it is disconnected or showing a deadline, otherwise every 15 seconds for pickers and every 45 seconds for other users. A missed hint can delay the display. A duplicate cannot change a commercial result ([QA-001](../quality/qa-001-live-convergence.md)).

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
- [R-010 · Deliver a published fact](r-010-deliver-a-published-fact.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
