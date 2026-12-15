---
type: Business Rule
title: "Command admission"
description: "The browser and API check request size, format, key and authority before acting on a command."
tags: [shared, rules]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:29Z" }
x-spec-id: "BR-011"
x-spec-owner: "Shared"
---
# BR-011 · Command admission

## Request

The browser sends a form or JSON to `POST /command` with its login and CSRF protection. The customer API accepts JSON at `POST /api/commands`. After authentication the command handler checks the body before the key. A missing or unreadable body, a body over 16,384 bytes or a non-JSON API request gives 400 `invalid_body`.

The browser form skips the CSRF field, parses the version as an unsigned integer and accepts `true`, `on`, `1` or `false`, `off`, `0` for boolean controls. Invalid form conversions give 400. The `Idempotency-Key` header takes precedence over a browser body's `key`. With JavaScript the browser sends a generated key in the header. A regular form uses the page's render time and form identifier as a fallback. Only the header works for the API. A missing, blank or over-100-byte key gives 400 `invalid_key`.

## Authority and result

The API refuses staff actions. For picker actions the handler checks the role before decoding the command. For other browser actions it decodes the Sales command before checking its role. A syntactically valid JSON value that is not an object, an unknown action, an unexpected field or invalid typed input gives 422 `invalid_input`. A forbidden action gives 403 `forbidden`.

A missing order or one owned by a different customer gives 404 `not_found`. A picker who needs the assignment and lacks it gets 403 `not_assigned`. Other business conflicts, including `key_reused` for different input under a successful key in the same area, account and action, give 409. A refusal leaves an unused key available. A storage error is a server failure. If the result is uncertain, retry the same request under its original key.

On success the API and browser requests for JSON receive the command acknowledgment. A regular form submission redirects to Orders for placement and answers, the market for basket changes or the relevant staff workspace.

## Related concepts

- [BR-006 · Visibility](br-006-visibility.md)
- [BR-009 · Idempotent intent](br-009-idempotent-intent.md)
- [BR-010 · Login and credential lifetime](br-010-login-and-credential-lifetime.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
- [UC-015 · Use the customer API](../operations/uc-015-use-the-customer-api.md)
- [FR-011 · Use the customer API](../requirements/fr-011-use-the-customer-api.md)
- [ADR-001 · One public application](../decisions/adr-001-one-public-application.md)
- [CMD-012 · ClaimPreparation](../commands/cmd-012-claimpreparation.md)
- [CMD-013 · TakeOverPreparation](../commands/cmd-013-takeoverpreparation.md)
- [CMD-014 · ReleasePreparation](../commands/cmd-014-releasepreparation.md)
- [CMD-015 · RecordPack](../commands/cmd-015-recordpack.md)
- [CMD-016 · OmitLine](../commands/cmd-016-omitline.md)
- [CMD-017 · WithdrawPack](../commands/cmd-017-withdrawpack.md)
- [CMD-018 · SubmitPreparation](../commands/cmd-018-submitpreparation.md)
- [CMD-001 · EditOffer](../commands/cmd-001-editoffer.md)
- [CMD-002 · SetBasketQuantity](../commands/cmd-002-setbasketquantity.md)
- [CMD-003 · RefreshTerms](../commands/cmd-003-refreshterms.md)
- [CMD-004 · PlaceOrder](../commands/cmd-004-placeorder.md)
- [CMD-005 · AnswerWeightProposal](../commands/cmd-005-answerweightproposal.md)
