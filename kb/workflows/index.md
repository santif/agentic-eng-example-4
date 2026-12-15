# Workflows

**How does the owner carry out the process from request to result?** Follow the steps in order, including the decisions, possible refusals, state changes and facts produced. Show where this part ends and what continues elsewhere.

- [WF-001 · Edit Offer](wf-001-edit-offer.md) - Sales checks the price, name and version of an offer edit, then stores the next version of the offer and announces the change.
- [WF-002 · Set Basket Quantity](wf-002-set-basket-quantity.md) - Sales checks the basket version, removes the line on zero or captures the current terms of a published offer, and advances the basket by one version.
- [WF-003 · Refresh Terms](wf-003-refresh-terms.md) - Sales replaces the name and price of every basket line with the current offer terms, or changes nothing if any line cannot be refreshed.
- [WF-004 · Place Order](wf-004-place-order.md) - Sales checks the basket against the catalogue, freezes its lines into a new order and empties the basket in one step.
- [WF-005 · Answer Weight Proposal](wf-005-answer-weight-proposal.md) - Sales finds the owner’s pending proposal, lets the deadline override a late answer and records the single outcome.
- [WF-006 · Expire Weight Proposal](wf-006-expire-weight-proposal.md) - Sales rechecks one proposal under the order lock and expires it only if it is still pending at or past its deadline.
- [WF-007 · Open Weight Proposal](wf-007-open-weight-proposal.md) - Sales checks that a reported weight is a genuine, current excess and opens a ten-minute proposal for the customer.
- [WF-008 · Withdraw Proposal](wf-008-withdraw-proposal.md) - Sales closes a pending proposal as withdrawn, or as expired once the deadline has passed, and remembers a withdrawal that arrives before its measurement.
- [WF-009 · Record Progress](wf-009-record-progress.md) - Sales checks one reported pack or omission against the order’s terms and decisions, then stores it and updates the estimate.
- [WF-010 · Confirm Order](wf-010-confirm-order.md) - Sales checks every line of a submitted preparation, then either requests a correction or confirms the final total as ready for pickup or unfulfilled.
- [WF-011 · Start Preparation](wf-011-start-preparation.md) - An accepted order creates one preparation for the picker queue.
- [WF-012 · Claim Preparation](wf-012-claim-preparation.md) - A picker claims open work that has no assignee.
- [WF-013 · Take Over Preparation](wf-013-take-over-preparation.md) - Another picker can take over editable work after fifteen minutes of counted inactivity.
- [WF-014 · Release Preparation](wf-014-release-preparation.md) - The assigned picker releases work without losing progress or outstanding decisions.
- [WF-015 · Record Pack](wf-015-record-pack.md) - Record an acceptable pack or set aside a heavier pack for the customer's decision.
- [WF-016 · Omit Line](wf-016-omit-line.md) - Record an explained omission for an available item or an approved pack.
- [WF-017 · Withdraw Pack](wf-017-withdraw-pack.md) - Ask Sales to withdraw a pack while the picker waits for an answer.
- [WF-018 · Submit Preparation](wf-018-submit-preparation.md) - Submit every item for confirmation and lock the work until Sales replies.
- [WF-019 · Apply Weight Decision](wf-019-apply-weight-decision.md) - Apply the result only to the matching measurement that is still waiting.
- [WF-020 · Reopen Line](wf-020-reopen-line.md) - Reopen the first item flagged for correction on the current submission.
- [WF-021 · Close Preparation](wf-021-close-preparation.md) - Close preparation after Sales confirms the current submission.
