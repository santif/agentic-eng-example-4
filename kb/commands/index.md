# Commands

**Who may request this change?** Name the intent, who can initiate it and what information identifies the target. State the authority, version or retry conditions that apply. Leave the decision itself to the workflow.

- [CMD-001 · EditOffer](cmd-001-editoffer.md) - Merchant supplies an offer reference, version, name, unit, price and visibility.
- [CMD-002 · SetBasketQuantity](cmd-002-setbasketquantity.md) - Customer selects a product, expected basket version and whole quantity.
- [CMD-003 · RefreshTerms](cmd-003-refreshterms.md) - Customer supplies the current basket version.
- [CMD-004 · PlaceOrder](cmd-004-placeorder.md) - Customer selects the current basket version and optional advance permission.
- [CMD-005 · AnswerWeightProposal](cmd-005-answerweightproposal.md) - Authenticated owner supplies a proposal identity and an explicit approval or decline.
- [CMD-006 · ExpireWeightProposal](cmd-006-expireweightproposal.md) - A scheduled pass or operator supplies a candidate proposal identity.
- [CMD-007 · OpenWeightProposal](cmd-007-openweightproposal.md) - A reported excess identifies the order, line, version and grams.
- [CMD-008 · WithdrawProposal](cmd-008-withdrawproposal.md) - A withdrawal request identifies the frozen measurement.
- [CMD-009 · RecordProgress](cmd-009-recordprogress.md) - A line update supplies the exact pack or omission.
- [CMD-010 · ConfirmOrder](cmd-010-confirmorder.md) - A submitted preparation carries the complete pack and revision.
- [CMD-011 · StartPreparation](cmd-011-startpreparation.md) - An accepted order supplies its identity and frozen commercial lines.
- [CMD-012 · ClaimPreparation](cmd-012-claimpreparation.md) - Picker identifies an available preparation and expected version.
- [CMD-013 · TakeOverPreparation](cmd-013-takeoverpreparation.md) - A different picker supplies the preparation and current version.
- [CMD-014 · ReleasePreparation](cmd-014-releasepreparation.md) - The current picker supplies a preparation and version.
- [CMD-015 · RecordPack](cmd-015-recordpack.md) - Assigned picker supplies preparation, version, line and positive quantity.
- [CMD-016 · OmitLine](cmd-016-omitline.md) - Assigned picker supplies the current version, line and omission reason.
- [CMD-017 · WithdrawPack](cmd-017-withdrawpack.md) - Assigned picker identifies the pending line on the current preparation version.
- [CMD-018 · SubmitPreparation](cmd-018-submitpreparation.md) - Assigned picker supplies the current preparation version.
- [CMD-019 · ApplyWeightDecision](cmd-019-applyweightdecision.md) - Sales reports the resolution and measurement identity.
- [CMD-020 · ReopenLine](cmd-020-reopenline.md) - Sales flags a product on a submitted revision.
- [CMD-021 · ClosePreparation](cmd-021-closepreparation.md) - Sales confirms pickup or an unfulfilled order for a revision.
