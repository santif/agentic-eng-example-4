---
type: Functional Requirement
title: "Decide an excess"
description: "Only the customer who placed the order can decide within ten minutes whether to pay for an exact heavier pack."
tags: [sales, requirements]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:01:18Z" }
x-spec-id: "FR-005"
x-spec-owner: "Sales"
---
# FR-005 · Decide an excess

## Required behavior

Only the customer who placed the order can decide whether to pay for a particular heavier pack. Sales allows ten minutes from opening the question.

## Acceptance

- The customer sees the weight, line price, additional cost, estimated totals for both choices and time remaining. Another customer cannot access the order or answer.
- The first valid answer or withdrawal before the deadline settles that pack. At or after the deadline, an unresolved question expires even if the customer tries to approve.
- Approval updates the estimate immediately. Decline or expiry counts the item as zero. A successful withdrawal permits a new pack with its own decision if needed.
- An answer to one pack never authorizes its replacement.

## Example

For 750 g of grapes at $4.50 per kg and a $2.00 avocado, 810 g would add $0.27. The customer sees $5.65 if accepted and $2.00 if omitted. An approval decided one millisecond before the deadline counts. At the deadline the answer returns Expired.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-003 · Apply a decision](../reactions/r-003-apply-a-decision.md)
- [R-007 · Sweep deadlines](../reactions/r-007-sweep-deadlines.md)
- [UC-003 · Answer proposal](../operations/uc-003-answer-proposal.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
