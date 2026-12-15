---
type: Business Rule
title: "Idempotent intent"
description: "Repeating an accepted request with the same identity and input returns its original result."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "BR-009"
x-spec-owner: "Shared"
---
# BR-009 · Idempotent intent

After checking access and decoding the request, the store identifies a retry by area, account, action and key. The key must contain non-whitespace text and fit in 100 bytes. The entire normalized input must match, including the requested version and default values.

A match returns the original command acknowledgment before checking current business state. A different input with the same identity fails with `key_reused`. This check comes before the current assignment, version and item checks. A refused first attempt leaves its key free. A conflict cannot erase the earlier successful result. Retrying an unavailable product after the merchant republishes it can therefore succeed. Each business recipient also records which published facts it has already applied.

## Example

Retry a basket change from 450.0 g to the equivalent spelling 450 g with the original key and version. The quantity is set only once. Changing it to 451 g with the same key conflicts. For a new action, use a fresh key.

## Related concepts

- [ADR-002 · Transactional integration](../decisions/adr-002-transactional-integration.md)
- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [FR-002 · Place a pickup order](../requirements/fr-002-place-a-pickup-order.md)
- [FR-010 · Replay safely](../requirements/fr-010-replay-safely.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [UC-001 · Place order](../operations/uc-001-place-order.md)
- [CMD-001 · EditOffer](../commands/cmd-001-editoffer.md)
- [CMD-002 · SetBasketQuantity](../commands/cmd-002-setbasketquantity.md)
- [CMD-003 · RefreshTerms](../commands/cmd-003-refreshterms.md)
- [CMD-004 · PlaceOrder](../commands/cmd-004-placeorder.md)
- [CMD-005 · AnswerWeightProposal](../commands/cmd-005-answerweightproposal.md)
- [CMD-012 · ClaimPreparation](../commands/cmd-012-claimpreparation.md)
- [CMD-013 · TakeOverPreparation](../commands/cmd-013-takeoverpreparation.md)
- [CMD-014 · ReleasePreparation](../commands/cmd-014-releasepreparation.md)
- [CMD-015 · RecordPack](../commands/cmd-015-recordpack.md)
- [CMD-016 · OmitLine](../commands/cmd-016-omitline.md)
- [CMD-017 · WithdrawPack](../commands/cmd-017-withdrawpack.md)
- [CMD-018 · SubmitPreparation](../commands/cmd-018-submitpreparation.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [BR-011 · Command admission](br-011-command-admission.md)
- [UC-014 · Submit preparation](../operations/uc-014-submit-preparation.md)
- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
