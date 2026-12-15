# Integration Events

**What can another area rely on receiving?** Identify the publisher, version and meaning of the message. Explain delivery, compatibility and duplicate handling. Keep the exact field definitions in the contract and the receiving action in reactions.

- [IE-001 · OfferChanged v1](ie-001-offerchanged-v1.md) - Sales announces that an offer changed. Only the product ID and published flag are sent.
- [IE-002 · BasketChanged v1](ie-002-basketchanged-v1.md) - Sales announces that one customer's basket changed; only the customer ID is sent.
- [IE-003 · OrderPlaced v1](ie-003-orderplaced-v1.md) - Sales hands a placed order and its fixed line terms to Fulfillment.
- [IE-004 · AssignmentChanged v1](ie-004-assignmentchanged-v1.md) - Fulfillment announces that a preparation changed; only the order ID is sent.
- [IE-005 · ExcessWeightMeasured v1](ie-005-excessweightmeasured-v1.md) - Fulfillment asks Sales to seek consent for a pack weighed above the allowance.
- [IE-006 · WithdrawalRequested v1](ie-006-withdrawalrequested-v1.md) - Fulfillment asks Sales to cancel the proposal for one measured pack.
- [IE-007 · WeightProposalOpened v1](ie-007-weightproposalopened-v1.md) - Sales announces a pending weight proposal and its deadline to the customer's views and the pilot observer.
- [IE-008 · WeightProposalResolved v1](ie-008-weightproposalresolved-v1.md) - Sales tells Fulfillment the final outcome for one measured pack.
- [IE-009 · LineChanged v1](ie-009-linechanged-v1.md) - Fulfillment reports one settled line so that Sales can check it and update progress.
- [IE-010 · ProgressChanged v1](ie-010-progresschanged-v1.md) - Sales tells the order's customer to reread the order's progress.
- [IE-011 · PickingSubmitted v1](ie-011-pickingsubmitted-v1.md) - Fulfillment hands Sales a complete numbered revision of every line for confirmation.
- [IE-012 · PickingCorrectionRequested v1](ie-012-pickingcorrectionrequested-v1.md) - Sales asks Fulfillment to redo one line of a specific submitted revision.
- [IE-013 · OrderReadyForPickup v1](ie-013-orderreadyforpickup-v1.md) - Sales announces the confirmed final amount and lets Fulfillment close the preparation.
- [IE-014 · OrderUnfulfilled v1](ie-014-orderunfulfilled-v1.md) - Sales announces that a confirmed order has nothing to collect and lets Fulfillment close the preparation.
