# Reviewing The Shop

Use this guide with a person who can judge the meaning. Start at the [knowledge index](../kb/index.md), read the directory question and open the complete entries for one block. The [facilitator](../kit/skills/knowledge-review/SKILL.md) presents them in the person's language. Project documents stay in English.

## First discussion

Imagine a customer ordering 750 g of grapes and an avocado. The customer allows a little extra weight. The picker finds a bunch weighing 788 g. The customer declines it and the picker supplies the avocado.

| Read the full document | Question to ask | What the example establishes |
| --- | --- | --- |
| [CTX-001 · Sales](../kb/contexts/ctx-001-sales.md) | Who decides whether to pay more? | Sales asks the customer and checks the result. Only the customer can authorize the extra cost. |
| [CTX-002 · Fulfillment](../kb/contexts/ctx-002-fulfillment.md) | Who handles the goods while the customer thinks? | The picker sets the bunch aside and can continue with the avocado. |
| [C-004 · Commercial order](../kb/concepts/c-004-commercial-order.md) | Is the order still valid if the grapes are missing? | Yes. The avocado makes the order ready for pickup at its agreed price. If nothing is supplied the order is unfulfilled. |
| [C-008 · Preparation](../kb/concepts/c-008-preparation.md) | Does handing the work to another picker start a new order? | No. The next picker continues the same work with the recorded items and pending decisions. |

**Why 788 g?** The [allowance](../kb/rules/br-007-advance-consent.md) reaches 787.5 g. The scale reports whole grams. At 787 g the picker can proceed. At 788 g the customer must decide. Even an approval leaves the physical pack to be recorded. Ask whether a new team member could explain who weighs, who authorizes and who confirms the amount.

### Evidence behind the explanation

- [Placement](../services/sales/domain/src/workflows/basket.rs) and [preparation](../services/fulfillment/domain/src/workflows/reactions.rs) show why an order can exist before a picker sees it.
- [Weight comparison](../services/fulfillment/domain/src/lib.rs), [answers](../services/sales/domain/src/workflows/answer.rs) and [final checks](../services/sales/domain/src/workflows/preparation.rs) establish the split of responsibility.
- [Boundary examples](../tests/decisions/tests/assignment.rs) and the [browser exercise](../tests/evolution.mjs) cover the whole-gram limit. [Recovery scenarios](../tests/recovery.mjs) cover release, takeover and the empty outcome. The four-document story combines these cases.

## How to facilitate each block

For each ID give the owner, status, full file link and current SHA-256. Ask the directory question and answer it with a concrete example. Then make these questions and answers explicit.

1. **Does this match current behavior?** Explain a success and an exception. Name the version, sources, experiments and any inference.
2. **Does it answer its own question?** A context names responsibilities. A rule determines an outcome. A workflow follows the process through its steps, decisions and possible stopping points.
3. **Can the intended reader use it?** Ask the reader to explain a consequence. Point out any ambiguous wording and show a direct rewrite.
4. **Do related entries agree?** Trace the other side of a handoff. Surface gaps and their practical effect, including differences between intended policy and observed behavior.

Offer **approve**, **correct** or **leave pending** independently for each exact revision. A change of wording or links needs a new digest. Keep a private progress record outside the bundle with block, ID, path, input digest, reviewer, decision, time, outstanding question and resulting binding when applicable. Leave unknown fields empty. Follow the [verification procedure](engineering.md#human-verification) only on explicit approval. A review of this pull request alone cannot verify a concept.

## Reading order

These blocks account for the 185 entries in the baseline. Split any block into smaller conversations as needed. Find an ID in its [directory](../kb/index.md) or use `make impact ID=WF-005` for the complete path, neighbors and evidence.

| Block | Question | Entries |
| --- | --- | --- |
| 01 | Who agrees to the purchase and who prepares it? | CTX-001–002, C-004, C-008 |
| 02 | Which price survives a catalogue change? | C-001–003 |
| 03 | When does an estimate become final? | C-005–007 |
| 04 | What survives a change of picker? | C-009–012 |
| 05 | When are two quantities equal? | C-016, VO-001–003, BR-008 |
| 06 | Which person, order, attempt and time matter? | C-013–014, VO-004–006 |
| 07 | When must the customer review the basket again? | FR-001–002, BR-001, UC-001, UC-006–008 |
| 08 | Who may record or omit a pack? | FR-003–004, BR-002–003, UC-002, UC-009–010 |
| 09 | What if an answer and a withdrawal overlap? | FR-005, FR-008, BR-004, BR-007, UC-003, UC-005, UC-011, UC-013 |
| 10 | What does the customer see after a correction? | FR-006, BR-005, UC-004, UC-014 |
| 11 | Who can read or change each view? | FR-007, FR-009, FR-011, BR-006, BR-010–011, UC-012, UC-015 |
| 12 | What can safely be retried? | C-017, FR-010, FR-012, BR-009, UC-016 |
| 13 | Can people finish the task and recover from errors? | UX-001–004, QA-004 |
| 14 | Which changes must stay consistent together? | AGG-001–004 |
| 15 | What may change next? | SM-001–004 |
| 16 | How does the store carry out an offer or basket edit? | CMD-001–003, WF-001–003 |
| 17 | When does a late answer expire? | CMD-004–006, WF-004–006 |
| 18 | What if the withdrawal arrives first? | CMD-007–008, WF-007–008 |
| 19 | Does a missing item have the same effect as an extra one? | CMD-009–010, WF-009–010 |
| 20 | How does an order enter the queue and change hands? | CMD-011–014, WF-011–014 |
| 21 | How can work be submitted after an answer? | CMD-015–018, WF-015–018 |
| 22 | Can a late reply close a newer submission? | CMD-019–021, WF-019–021 |
| 23 | What is visible to each reader? | QRY-001–007 |
| 24 | What happens locally from publication to assignment? | EV-001–004, R-001 |
| 25 | Which fact records a decision about a pack? | EV-005–008, R-002–003 |
| 26 | How does recorded progress reach a final result? | EV-009–014, R-004–005 |
| 27 | How do scheduling, access and recovery interact? | R-006–011, QA-001–003 |
| 28 | What crosses a boundary when an order changes? | C-015, IE-001–004 |
| 29 | How is a proposal identified across areas? | IE-005–008 |
| 30 | How are progress, corrections and confirmation delivered? | IE-009–014 |
| 31 | Which numerical examples can be reproduced? | AC-001–006 |
| 32 | Why separate the decision from persistence? | ADR-001, ADR-006, ADR-010 |
| 33 | Why use these delivery, time and monetary choices? | ADR-002, ADR-004–005 |
| 34 | How do the login, live channel and workspaces interact? | ADR-003, ADR-007–008 |
| 35 | What can a person authorize and what can evidence establish? | ADR-009, GOV-001 |

## Baseline and coverage

The reference application is `main` at `34c4505ff3a704679acaa65f70f5f979640060ef`. The scope covers the store's user-visible and operational behavior, its domain model and technical decisions. The [evidence map](../tests/trace.json) records sources for individual entries. Directory indexes supply the writing conventions. Operational setup belongs in the [runbook](operations.md). Exact transport definitions live in the [contracts](../contracts/).

| Area | Examined paths | Evidence and limits |
| --- | --- | --- |
| Catalogue, basket, orders, consent and receipts | [Web entry points](../app/src/web.rs), [Sales](../services/sales/), [shopping views](../app/resources/views/) | Source, decision examples, [customer journey](../tests/journey.mjs) and [changed terms](../tests/evolution.mjs). Some input combinations have source evidence only. |
| Assignment, quantities, replacement and submission | [Fulfillment](../services/fulfillment/), [handoff](../tests/decisions/tests/handoff.rs), [corrections](../tests/decisions/tests/assignment.rs) | Source, browser and failure scenarios. Inconsistent submissions were exercised as injected examples. Ordinary picker actions cannot submit a waiting item. |
| Login, API, permissions and live updates | [Identity](../app/src/identity.rs), [ingress](../infra/edge.mjs), [browser](../app/resources/js/shop.js) | Source, [access](../tests/access.mjs), [lifetime](../tests/lifetimes.mjs), [API](../tests/pkce.mjs), [reconnection](../tests/reconnect.mjs) and [interaction](../tests/interaction.mjs) scenarios. Human usability and assistive technology assessment remain open. |
| Publication, delivery, timing and recovery | [Delivery](../app/src/delivery.rs), [jobs](../app/src/jobs.rs), [support](../services/support/src/), [event checks](../services/messages/src/validation.rs) | Source and [fault injection](../tests/recovery.mjs) in both modes, [observer recovery](../tests/workflow.mjs) in pilot mode and [inline refresh](../tests/inline.mjs). No claim about all possible delivery orders. |
| Storage, boundaries, calculations and trust | [Sales schema](../services/sales/infra/migrations/001.sql), [Fulfillment schema](../services/fulfillment/infra/migrations/001.sql), [decision runner](../tests/decisions/src/main.rs), [verification](../kit/tools/src/main.rs) | Installed [storage checks](../tests/storage.mjs), contract examples, 34 calculation inputs, drift checks and extraction. A matching digest identifies content. It cannot establish human intent. |

### Findings to discuss

- **Takeover after submission.** [The queue](../kb/queries/qry-006-listpreparations.md) can offer takeover after fifteen minutes even when Sales has yet to reply. [The action](../kb/workflows/wf-013-take-over-preparation.md) refuses submitted work. This follows from the read and write conditions. Whether to hide the option is a product question.
- **Display and input limits.** [The editor](../kb/design/ux-002-catalogue-editor.md) can accept a name that exceeds the server's byte limit. A competing rename can also display the same previous and current price. Try a long accented name and a rename before judging the feedback.
- **Contract coverage.** A payload can pass the [event schema](../contracts/events.schema.json) with a zero measurement version but fail [runtime validation](../services/messages/src/validation.rs). Conversely, extra fields forbidden by the schema can be ignored when decoding. The [delivery entry](../kb/reactions/r-010-deliver-a-published-fact.md) explains recovery. Any change to acceptance policy needs a separate decision.
- **No implied guarantees.** A refused first command leaves its key available. A matching retry of an accepted command can return its old acknowledgment after work changes hands. A newly issued command must pass current authorization and state checks. A customer answer decided at expiry can return Expired while a later new answer is refused. Compare [retries](../kb/rules/br-009-idempotent-intent.md), [acknowledgments](../kb/concepts/c-017-command-acknowledgment.md) and [answers](../kb/workflows/wf-005-answer-weight-proposal.md).

### Reproduce the evidence

Use `make kb-status` for current editorial state. Run `make check` and `make okf-upstream`, then `make attest` followed by `make verify-receipt` without editing the tree. See [the acceptance guide](acceptance.md) for the isolated live suite and local packet of complete file digests and nine screen captures. Do not use an old packet after an edit.

The live run on the reference application used an isolated disposable stack on 2026-12-15. The 95th percentile was 213 ms for 20 catalogue changes and 827 ms for 20 session recoveries across four broadcast restarts. These local observations do not establish production performance or accessibility conformance.

Fresh T3 sessions tried writing, reverse auditing, looking up a picker action and facilitating a Spanish discussion. Fable identified refusal replay and the missing link between delivery counts and the worker log. Gemini distinguished who confirms an order and questioned ambiguous wording about extra weight. Grok challenged simultaneous expiry and submission and tried the skills in unrelated domains. A trial inferred confirmation from availability alone. After clarifying the instructions, a new trial identified the missing condition and withheld approval. The [portable exercises](../kit/README.md#trial-prompts) allow a different team to repeat the reading tests.
