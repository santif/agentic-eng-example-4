---
type: Workflow
title: "Refresh Terms"
description: "Sales replaces the name and price of every basket line with the current offer terms, or changes nothing if any line cannot be refreshed."
tags: [sales, workflows]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:12:53Z" }
x-spec-id: "WF-003"
x-spec-owner: "Sales"
---
# WF-003 · Refresh Terms

## Input

The workflow starts when a customer sends [RefreshTerms](../commands/cmd-003-refreshterms.md) with the basket version they last saw.

For a new request Sales reads the customer’s basket and the offers for all of its lines. It locks the basket until the workflow ends and holds those offers steady, so a merchant’s edit of one of them waits until the refresh commits.

## Decision and ordering

1. **Replay.** If the customer already had this request accepted under the same idempotency key, Sales returns the original acknowledgment and stops. The same key with different content is refused as `key_reused`.
2. **Version.** The version in the request must equal the basket version. Otherwise the refresh is refused as `basket_changed`.
3. **Each line, in product reference order.**
   - The offer must exist and be published. Otherwise the refresh is refused as `unavailable`.
   - The offer must still be sold in the line’s unit. Otherwise the refresh is refused as `unit_changed`, because a quantity in grams has no meaning in pieces.
   - The line takes the offer’s current name and price. Its quantity stays.
4. **Commit.** Sales advances the basket version by one, stores the basket, records the acknowledgment and records `BasketChanged` in one transaction.

The first line that fails decides the refusal. A refused refresh changes no line, including the lines that were checked before the failing one, and the basket keeps its version. Refreshing an empty basket succeeds and advances its version.

## Output

The customer receives an acknowledgment with an identifier and the decision time. Every line of the [Customer basket](../aggregates/agg-002-customer-basket.md) now carries the offer’s current name and price for the customer to review, following [Agreed terms](../rules/br-001-agreed-terms.md), and the basket is one version higher. [BasketChanged](../events/ev-002-basketchanged.md) names the customer.

The workflow ends here. For an outdated basket the customer reads the latest version first. An unavailable product or changed unit can be removed by setting its quantity to zero before refreshing again.

For example, a basket holds 450 g of grapes captured at $2.00 per kilogram. The merchant raises the price to $6.00. A refresh moves the line to $6.00 and keeps 450 g. If the merchant had unpublished grapes instead, the refresh would be refused as `unavailable` and the line would keep $2.00.

## Related concepts

- [CMD-003 · RefreshTerms](../commands/cmd-003-refreshterms.md)
- [UC-008 · Refresh terms](../operations/uc-008-refresh-terms.md)
- [BR-001 · Agreed terms](../rules/br-001-agreed-terms.md)
- [EV-002 · BasketChanged](../events/ev-002-basketchanged.md)
- [AGG-002 · Customer basket](../aggregates/agg-002-customer-basket.md)
