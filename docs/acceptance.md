# Product acceptance

## Scope and authority

Review a particular version of the [knowledge bundle](../kb/index.md) and the three workspaces below. Record who made each decision, when, the reviewed content digest and any exceptions. The commercial rules, visual quality, assistive technology and operational trade-offs are separate decisions. A successful computation or browser journey cannot sign any of them.

Run `make review-packet` after the complete disposable browser suite. The live suite records a runtime and browser-test fingerprint before it starts. A successful finish verifies it again and records the nine capture hashes. The local packet under `target/evidence/review.md` checks those hashes and links the actual screens. It identifies the deterministic source receipt separately. The accompanying `target/evidence/knowledge.md` lists the path, state and file digest of every concept, grouped by owner. Do not publish credentials, cookies, captured requests or local login metadata. Only sanitized observations and fictional fixtures belong in a handoff.

## What to inspect

| Flow | Evidence and annotations | Decision for a person |
| --- | --- | --- |
| Mobile customer | Start at the basket in the changed-price capture. The old amount and current terms must be distinct, with the requested quantity intact. Compare the checkout and decision captures. The initial $5.38 order can become $5.65 or $2.00. | Can the buyer predict the cost of approval, rejection and silence, including the ten-minute deadline, without help? |
| Keyboard catalogue | In the conflict capture, find the pending $4.71 draft, the other editor's new $4.55 price and the recovery action. Inspect long names and the saved price history. | Is the competing value clear? Is reloading deliberate, and is the current editing position preserved? |
| Tablet picking | Find the actual quantity and the approval wait in the picking capture. Check the receipt after the customer's return. Follow a second order with a declined 788 g pack. | Can the picker distinguish waiting, ready to pack, omitted and submitted from a distance? Are the targets comfortable to operate by touch? |
| Accessibility | Repeat the tasks by keyboard, at 200% zoom and with reduced motion. Use a screen reader to inspect headings, labels, reading order, status changes, error recovery and countdown behavior. | Record the browser, assistive technology, completion or blockage, and any guidance required. Accessibility-tree and axe results cover only part of this review. |
| Domain and operations | Review [rules](../kb/rules/index.md), [requirements](../kb/requirements/index.md), [decisions](../kb/decisions/index.md) and [adoption risks](adoption.md). | Confirm the product semantics, login exposure limits, retention and the single-store throughput trade-off. |

## Choices for the owner

- Confirm whether recording a pack should remain final for the picker. The current rules allow withdrawal while waiting, omission with a reason and corrections requested by Sales. They do not give a picker an unrestricted undo after a physical pack is recorded.
- Confirm the agreed behavior on a heavier pack. Advance consent applies per weighed item on this order. A decline or expiry removes the line. Only withdrawal allows the picker to propose a different pack before resolution.
- Confirm the boundaries for an initial store. One application hosts both contexts. Only customers have an external API. Loss of fresh web authority ends access, including during a scheduler outage. The workflow observer is optional.
- Record the reviewed revisions, any design blockers and the result of the hands-on accessibility exercise. Keep rejected or unreviewed items in draft.

## Current decision

Human review is pending. Keep the authored concepts in draft until an identified person explicitly verifies the reviewed revision. The owner can approve a subset. Record only its actual scope and keep all other items open. Update source-bound evidence after an approved editorial change.
