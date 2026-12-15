# Engineering with agents

Start with [the routing skill](../kit/skills/flow/SKILL.md) and [the local conventions](../kb/governance/gov-001-authoring-and-evidence.md). The customer, merchandiser and picker have distinct journeys. Select the owning context before changing application code. For a change to an agreed rule, show the impact and examples to the owner before changing meaning. Handle implementation-only fixes against the existing examples.

## Follow one decision

Start with `make impact ID=WF-005`. [AnswerWeightProposal](../kb/commands/cmd-005-answerweightproposal.md) names the intent. [The workflow](../kb/workflows/wf-005-answer-weight-proposal.md) describes ownership, ordering and expiry. [The local fact](../kb/events/ev-008-weightproposalresolved.md) records the outcome. [Its published form](../kb/integration-events/ie-008-weightproposalresolved-v1.md) maps to [ApplyWeightDecision](../kb/commands/cmd-019-applyweightdecision.md) in Fulfillment. The customer reads [ListMyOrders](../kb/queries/qry-003-listmyorders.md) on the orders tab. The shop query composes the same projection.

Use `make impact ID='services/sales/domain/src/workflows/answer.rs#answer_weight_proposal'` to reverse that lookup. Test the decision with explicit time, exercise both service entry points with in-memory ports, then run the serialized deadline cases on the disposable stack. The example has one message format. A change to a shared value can change the published fields. Review the event schema, examples, producer and subscribers together. Run the contract checks and round-trip tests before deploying them together.

## From intent to evidence

1. Run `make trace` and query `target/traceability.json` for the smallest relevant slice. The registry is [project.toml](../project.toml). The [evidence map](../tests/trace.json) associates rule rows with tests, interfaces and runtime evidence.
2. Record the change in the OKF bundle. Keep the index, description, status, actor and generation metadata consistent. A new owner decision belongs in the decision register. Human approval is never synthesized.
3. Update affected schemas and negative examples. Run `make contracts-check`. Implement decisions in the pure crates first. Pass time and I/O through application operations. Keep browser-facing changes in the Laravel application.
4. Run `make check`. The isolated drift tests alter fifteen structural assumptions, three computation receipts, an approval preimage and an approved revision. A separate check mutates all seven contract and sample files. Every mutation must be detected. The project manifest constrains the dependencies of the shared kernel, transport messages and port types as well as those of each context. The checks read package aliases, local paths and target-specific dependencies. The extraction check copies the portable kit into another directory and builds it independently.
5. Run `make attest`. The local receipt identifies source bytes and executed deterministic tests. Compare its digest after changes. Working-file evidence carries neither a commit identity nor a human stamp.
6. Exercise the [business journey](../tests/features/pickup.feature) and [workspaces](../app/resources/features/market.feature) with separate identities. Browser observations in `target/evidence` include screenshots and timing samples. Ask an independent verifier to execute the scenarios from a clean environment. Record explicit human design acceptance separately.

## Evolution exercise

Trace FR-008 through BR-007, UC-005, the placement JSON shape, agreed terms, quantity checks, the checkout option and acceptance tests. Work a 750 g example with 787 g and 788 g packs. Verify that price consent stays per line, previous orders retain their original terms and the actor cannot authorize a replacement using an old response. Compare files touched and interventions when repeating with a fresh agent. The current change demonstrates the behavior. It supplies no independent productivity comparison.

## Framework guidance

Six Laravel Rust skeleton skills live under `app/.agents/skills` with the upstream license. Use application writing, validation, authorization, queues and workflows, testing, and upgrade guidance when applicable. The documentation locator reads the framework version resolved by Cargo. Domain code, contracts, the governance kit and acceptance evidence remain independent of the application framework. Agent-specific process rules live under `kit/skills` and are linked at the root.

## Retrieval, verification and handoff

Run `make impact ID=FR-008` to find checkout, the two decision sites, price presentation, the view, wire state and acceptance. Use `make impact ID='services/sales/domain/src/lib.rs#maximum'` for a named symbol, or pass a whole path for a broader search. The index under `target/` includes forward and reverse lookup. It covers mapped dependencies, so inspect unmapped callers before reducing a test selection.

The evidence digest includes SQL migrations and Rust modules under `services/`, including subdirectories named `storage`. The manifest excludes generated runtime files under `app/storage`. The drift tests verify both cases.

The offline gate is `make handoff` after dependencies have been fetched. The full gate adds schema and UI checks, application tests and independent toolkit extraction. Run `make okf-upstream` for the checksum-pinned reference checker. It needs uv, sha256sum and a cached or downloadable checker and PyYAML. All validation runs locally.

The four pickup scenarios and three workspace scenarios have [bindings](../tests/scenarios.json) to browser suites. The checker verifies the normalized scenario text and suite names. For example, `python3 tests/scenarios.py 'A customer chooses flexibility for this order only'` runs the evolution suite on a disposable stack. It selects a suite by scenario name. Assertions are implemented in Playwright. On a meaning change, inspect the assertions before updating a scenario digest.

`python3 tests/evolution-fixture.py` produces a fresh exercise in an ignored directory without credentials, run data, dependencies or a solution script. It preserves the approved specification, wire shape and tests while removing checkout controls and disabling the implementation. Give the agent only that directory and the approved change. Confirm a red test first. Keep changes inside the fixture. The author verifies the proposed patch independently before carrying any part into the main implementation.

## Human verification

Use the [assisted review guide](kb-review.md) and [review skill](../kit/skills/knowledge-review/SKILL.md). Explain each entry in the reviewer's language. Share exact files, contrary cases and the evidence for each finding. A readability question or a suggestion to change wording leaves the decision open.

`make kb-status` groups editorial state by type. Draft means that the content is available for use and review. It carries no human verification. `make review-packet` verifies the deterministic receipt and prepares the design review after the real journeys. Follow the [acceptance guide](acceptance.md).

1. Present the complete Markdown file and its `sha256sum PATH` result, including front matter, body, links and line endings. A change to any of them needs a new reading.
2. Only after the named reviewer approves that exact revision, run `cargo run --locked -p specctl -- kb stamp human:IDENTIFIER PATH SHA256` with the person's actual identifier and the displayed digest. The tool rereads the file and refuses a different input.
3. The tool sets the status to stable, records the reviewer and time, then computes a second SHA-256 on that stamped text. It inserts the result in `x-spec-reviewed-sha256`. Run `make trace` to recompute the second hash with only that line removed. The complete stamped file has its own distinct hash. This local binding cannot authenticate the reviewer.
4. Keep the decision, reviewer, time, input digest and stamped binding in the authorized progress record. Before editing, clear both verification and review digest, restore draft status and update generation metadata. Present the complete new revision again, including any changed neighbors. Recompute evidence receipts after changes.

In this host, use `[ID · Title](relative-path)` once per relationship in the related list and an ordinary descriptive link in the body. Mirror relationships and evidence paths in [the map](../tests/trace.json). Regenerate the directory's description verbatim from each changed entry. Keep agent instructions outside the OKF file inventory.

## What the checkout exercise exposed

A fresh implementer received a local export with the specification, API shape, fixtures and failing checks. The export lacked the working preference, presenter and checkout control. The exercise generator checks every substitution against the current source during `make check`. In the generated copy, run `cargo test --locked -p decision-examples --test handoff` to observe the missing permission and price ceiling before implementing the change. The first impact query found three of the five production change points directly. Following agreed terms found the shared wire type. The presenter that calculated the maximum was missing even after that hop. Finding it required a code search. The reverse lookup for one domain file also returned 38 identifiers, which made it a poor test selector.

The trial took about 13.5 minutes of elapsed agent time. It touched eleven files including five production files, domain and cross-context tests, a golden request, the contract check and evidence mappings. Four staged tests and the 751 g calculation failed first. The implementer reported 28 passing offline tests and five detected rule mutations, with no human intervention during implementation. This was a prepared change with the rule already supplied. It supplies no estimate of discovery, owner discussion, browser verification or production engineering time.

The resulting changes to the workflow were concrete.

- FR-008 now retrieves both domain implementations, the wire type, the Sales presenter and both views directly. Symbol lookup narrows searches for the allowance and maximum. The reader must still consider unmapped callers.
- AC-005 checks both contexts and the $3.54 maximum for a 750 g line. An isolated replay detected a missing allowance at 751 g and passed all 34 calculations once the implementation was restored. This replay used an existing implementation. It was not a second independent implementation.
- Checkout defaults to ask-first. Every stored order line and published placement carries an explicit preference. A declined or expired pack omits the line, withdrawal allows a new proposal, and permission applies only to weighed lines. These choices are visible in [BR-007](../kb/rules/br-007-advance-consent.md).
- Browser assertions check both sides of the 787.5 g boundary and verify the default on a new order. Browser acceptance, the deterministic computation and editorial approval have distinct records.
