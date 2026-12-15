---
type: Authoring Policy
title: "Authoring and evidence"
description: "Contributors maintain one current definition per meaning. Only an explicit human decision verifies an exact revision."
tags: [shared, governance]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:55:13Z" }
x-spec-id: "GOV-001"
x-spec-owner: "Shared"
---
# GOV-001 · Authoring and evidence

## Authorship

Keep each concept's permanent ID, owner, descriptive title, generation actor and time, reciprocal links and matching directory entry. Use English. Answer the question in the directory guide for its intended reader. State the behavior users can rely on, including exceptions. Keep wire formats in contracts and operating instructions in runbooks.

To describe the running system, compare the definition with the responsible code, related entries and observable examples. Look for behavior with no definition as well. Agents assess language and meaning in context. Bring conflicting evidence and proposals to the owner. Agree on changes of meaning before changing the rule, contract, tests and implementation together.

## Human verification

Draft entries await a decision. Show the person the complete file and its SHA-256, explain the meaning with an example and disclose gaps and uncertainties. Only explicit approval of that revision by an identified person permits promotion to stable. A changed file requires another decision. Keep unresolved and refused items unverified.

The stamp checks the supplied digest against the complete input, records the human actor and time and binds the resulting document with a separate digest that excludes its own digest line. An edit invalidates that verification. Remove superseded verification and digest fields, update generation metadata and return the entry to draft. Preserve the ID and link a successor on deprecation.

## Reproducible evidence

The evidence map connects each entry to the implementation and examples. For each computation, give the executor the ID and exact input from its linked rule table. It runs the declared Python source in isolation. The artifact is SHA-256 over the source bytes, a zero byte and the UTF-8 input. The computation record contains the ID, input, artifact and output. The verifier repeats the calculation.

The local evidence receipt also binds source files, named passing tests and results from the independent domain runner. Keep that receipt, observations from a running application and human decisions distinct. None can stand in for another.

## Related concepts

- [AC-001 · Consent deadline](../computations/ac-001-consent-deadline.md)
- [AC-002 · Takeover eligibility](../computations/ac-002-takeover-eligibility.md)
- [AC-003 · Pack decision](../computations/ac-003-pack-decision.md)
- [AC-004 · Pickup total](../computations/ac-004-pickup-total.md)
- [AC-005 · Flexible pack decision](../computations/ac-005-flexible-pack-decision.md)
- [AC-006 · Canonical whole quantity](../computations/ac-006-canonical-whole-quantity.md)
- [ADR-009 · Independent evidence](../decisions/adr-009-independent-evidence.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
