---
type: Domain Concept
title: "Command acknowledgment"
description: "A successful request returns a reference and decision time, with the outcome for a weight answer."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:14:41Z" }
x-spec-id: "C-017"
x-spec-owner: "Shared"
---
# C-017 · Command acknowledgment

A command acknowledgment confirms that the store accepted one request. The identifier (`id`) names that request. For a new order or a new offer it also becomes the order or offer reference. The time (`at`) is the database time of the decision in milliseconds since the Unix epoch.

An answer also includes `outcome`. An acknowledgment with `Expired` means Sales found the proposal still pending but decided the answer at or beyond the deadline. If a previous action already resolved it, a new answer is refused as `already_resolved`. Other commands omit this field.

A retry of the same accepted request returns the same acknowledgment. Read the current view to see what has happened since. The customer's receipt comes later, once Sales has checked what was actually supplied.

## Related concepts

- [BR-009 · Idempotent intent](../rules/br-009-idempotent-intent.md)
- [C-007 · Receipt](c-007-receipt.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [VO-005 · Decision time](../values/vo-005-decision-time.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [ADR-006 · Context-owned persistence](../decisions/adr-006-context-owned-persistence.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [CMD-001 · EditOffer](../commands/cmd-001-editoffer.md)
- [CMD-002 · SetBasketQuantity](../commands/cmd-002-setbasketquantity.md)
- [CMD-003 · RefreshTerms](../commands/cmd-003-refreshterms.md)
- [CMD-004 · PlaceOrder](../commands/cmd-004-placeorder.md)
- [CMD-005 · AnswerWeightProposal](../commands/cmd-005-answerweightproposal.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [BR-011 · Command admission](../rules/br-011-command-admission.md)
- [WF-004 · Place Order](../workflows/wf-004-place-order.md)
- [CMD-012 · ClaimPreparation](../commands/cmd-012-claimpreparation.md)
- [CMD-013 · TakeOverPreparation](../commands/cmd-013-takeoverpreparation.md)
- [CMD-014 · ReleasePreparation](../commands/cmd-014-releasepreparation.md)
- [CMD-015 · RecordPack](../commands/cmd-015-recordpack.md)
- [CMD-016 · OmitLine](../commands/cmd-016-omitline.md)
- [CMD-017 · WithdrawPack](../commands/cmd-017-withdrawpack.md)
- [CMD-018 · SubmitPreparation](../commands/cmd-018-submitpreparation.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
