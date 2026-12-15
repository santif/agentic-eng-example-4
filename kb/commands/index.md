# Commands

**Who may request this change?** Name the intent, who can initiate it and what information identifies the target. State the authority, version or retry conditions that apply. Leave the decision itself to the workflow.

- [CMD-001 · EditOffer](cmd-001-editoffer.md) - A merchant creates an offer or replaces the name, unit, price and visibility of an existing one.
- [CMD-002 · SetBasketQuantity](cmd-002-setbasketquantity.md) - A customer sets the quantity of one product in their own basket, or removes it with zero.
- [CMD-003 · RefreshTerms](cmd-003-refreshterms.md) - A customer asks Sales to bring every line of their basket up to the current offer name and price.
- [CMD-004 · PlaceOrder](cmd-004-placeorder.md) - A customer turns their current basket into an order and chooses whether to allow up to 5% extra weight in advance.
- [CMD-005 · AnswerWeightProposal](cmd-005-answerweightproposal.md) - The customer who owns an order approves or declines one weight proposal.
- [CMD-006 · ExpireWeightProposal](cmd-006-expireweightproposal.md) - The deadline sweep, a manual catch-up or the consent observer asks Sales to expire one proposal whose deadline has passed.
- [CMD-007 · OpenWeightProposal](cmd-007-openweightproposal.md) - Fulfillment reports a measured weight above the agreed limit, and Sales is asked to open a proposal for that measurement.
- [CMD-008 · WithdrawProposal](cmd-008-withdrawproposal.md) - Fulfillment withdraws a measurement, and Sales is asked to close the matching proposal or prevent it from opening.
- [CMD-009 · RecordProgress](cmd-009-recordprogress.md) - Fulfillment reports the pack or omission recorded for one order line, and Sales is asked to update the order’s progress.
- [CMD-010 · ConfirmOrder](cmd-010-confirmorder.md) - Fulfillment submits a finished preparation, and Sales is asked to check it and confirm the order’s final result.
- [CMD-011 · StartPreparation](cmd-011-startpreparation.md) - Sales asks Fulfillment to prepare the goods for one order.
- [CMD-012 · ClaimPreparation](cmd-012-claimpreparation.md) - An authenticated picker requests exclusive assignment of an unclaimed preparation at an expected version.
- [CMD-013 · TakeOverPreparation](cmd-013-takeoverpreparation.md) - An authenticated picker requests reassignment of another picker's inactive preparation at its current version.
- [CMD-014 · ReleasePreparation](cmd-014-releasepreparation.md) - The assigned picker returns an editable preparation to the shared queue at its current version.
- [CMD-015 · RecordPack](cmd-015-recordpack.md) - An assigned picker submits a positive whole-number pack quantity for an order line on the current preparation version.
- [CMD-016 · OmitLine](cmd-016-omitline.md) - An assigned picker submits a zero quantity and shortage reason for an order line on the current preparation version.
- [CMD-017 · WithdrawPack](cmd-017-withdrawpack.md) - An assigned picker requests cancellation of the pending excess-weight measurement on a line at the current preparation version.
- [CMD-018 · SubmitPreparation](cmd-018-submitpreparation.md) - An assigned picker submits a completed preparation at its current version for commercial confirmation.
- [CMD-019 · ApplyWeightDecision](cmd-019-applyweightdecision.md) - A resolved Sales weight proposal delivers an approval, decline, expiry or withdrawal for one measurement attempt.
- [CMD-020 · ReopenLine](cmd-020-reopenline.md) - A Sales correction request flags one product on a submitted revision for re-picking.
- [CMD-021 · ClosePreparation](cmd-021-closepreparation.md) - A confirmed pickup or unfulfilled Sales settlement requests closure of the matching submitted preparation revision.
