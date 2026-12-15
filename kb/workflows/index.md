# Workflows

**How does the owner carry out the process from request to result?** Follow the steps in order, including the decisions, possible refusals, state changes and facts produced. Show where this part ends and what continues elsewhere.

- [WF-001 · Edit Offer](wf-001-edit-offer.md) - Check the name and price.
- [WF-002 · Set Basket Quantity](wf-002-set-basket-quantity.md) - Reject stale versions.
- [WF-003 · Refresh Terms](wf-003-refresh-terms.md) - Require the same version, available offers and unchanged units.
- [WF-004 · Place Order](wf-004-place-order.md) - Check the version, reject an empty basket, then compare each line with the catalogue.
- [WF-005 · Answer Weight Proposal](wf-005-answer-weight-proposal.md) - Hide foreign orders before checking the proposal.
- [WF-006 · Expire Weight Proposal](wf-006-expire-weight-proposal.md) - Recheck state under the lock.
- [WF-007 · Open Weight Proposal](wf-007-open-weight-proposal.md) - Check the agreed limit and current version.
- [WF-008 · Withdraw Proposal](wf-008-withdraw-proposal.md) - Honor the first resolution.
- [WF-009 · Record Progress](wf-009-record-progress.md) - Reject invalid terms or missing lines.
- [WF-010 · Confirm Order](wf-010-confirm-order.md) - Validate every line and the complete set.
- [WF-011 · Start Preparation](wf-011-start-preparation.md) - Create one open unassigned preparation.
- [WF-012 · Claim Preparation](wf-012-claim-preparation.md) - Require an open matching version.
- [WF-013 · Take Over Preparation](wf-013-take-over-preparation.md) - Require an assigned open preparation and at least fifteen active idle minutes.
- [WF-014 · Release Preparation](wf-014-release-preparation.md) - Check assignment and version.
- [WF-015 · Record Pack](wf-015-record-pack.md) - Check assignment and open line.
- [WF-016 · Omit Line](wf-016-omit-line.md) - Map explicit zero to omission.
- [WF-017 · Withdraw Pack](wf-017-withdraw-pack.md) - Require a pending measurement.
- [WF-018 · Submit Preparation](wf-018-submit-preparation.md) - Require each line to be settled.
- [WF-019 · Apply Weight Decision](wf-019-apply-weight-decision.md) - Require a waiting line at the matching version.
- [WF-020 · Reopen Line](wf-020-reopen-line.md) - Ignore unrelated revisions.
- [WF-021 · Close Preparation](wf-021-close-preparation.md) - Close the matching submitted revision.
