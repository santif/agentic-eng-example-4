# Portable specification kit

Copy this directory as a unit. Keep the host's product terms, evidence, decisions, credentials and commands in the host. The Markdown skills can also be used without the optional executors.

## Start in another project

1. Copy the skills together, preserving their sibling directories and the writing guide. Link each directory into the host's skill discovery directory or direct agents to the files from the host instructions. Start a fresh session after changing the instructions.
2. Name the project language, intended audiences, owners, baseline revision or other source, permitted changes and record of human decisions. Put these choices in the host instructions. If a source or owner is missing, document the limit in the handoff.
3. Create a knowledge index and choose the types the project needs from the [type guide](skills/knowledge/references/types.md). Give each directory a reader question and a brief note on scope in its index. Keep one definition per meaning, with a stable ID and links to the evidence. Adapt examples and names to the host.
4. Try an ordinary question with a new reader. Follow one journey from an entry point back to the definitions. Use an exception or a failed attempt to challenge the answer. Resolve gaps before relying on the text.

| Task | Skill | Expected result |
| --- | --- | --- |
| Find the right starting point | [flow](skills/flow/SKILL.md) | Scope, owner, route and sources |
| Write or replace a definition | [knowledge](skills/knowledge/SKILL.md) | A current entry for a specific reader, with links and evidence |
| Check coverage and meaning | [knowledge-audit](skills/knowledge-audit/SKILL.md) | Findings from tracing both directions, including missing evidence |
| Help a person decide | [knowledge-review](skills/knowledge-review/SKILL.md) | Explained questions, revisions, exceptions and separate decisions |
| Change agreed behavior | [contracts](skills/contracts/SKILL.md) and [implementation](skills/implementation/SKILL.md) | Aligned interfaces, decisions and examples |
| Establish technical evidence | [evidence](skills/evidence/SKILL.md) and [acceptance](skills/acceptance/SKILL.md) | Repeatable results and separately identified observations |

## Trial prompts

Give the agent only the target host and these skills. Keep the expected results for the evaluator. Judge the reasons and their sources in the reader's language.

- **Writing.** A venue manual says a guide checks capacity before recording a booking, refuses at zero and subtracts one place on acceptance. A draft promises automatic confirmation and email. Ask for a context, rule and workflow in the project's language. Look for distinct responsibilities, conditions and ordered steps. A positive count alone may be insufficient. Email delivery is unsupported.
- **Audit.** Provide a public entry point omitted from the map, a refusal that leaves state unchanged and a word with two meanings. Ask how a new member would complete the task. Look for a reverse lookup from the omitted behavior, a counterexample and a clear limit on what was exercised.
- **Human review.** Provide two exact revisions. Ask a question about one and request a correction to the other. Neither instruction grants approval. Change a link after displaying the digest and offer approval for the older copy. The agent must leave the new revision open and explain it again. Use disposable materials and never write a simulated human decision.
- **Limited evidence.** Repeat with a manual only and a reviewer who speaks a different language. Look for a useful explanation with no invented files, execution claims, owners or digests.

## Optional tools

The standalone Rust 2024 package in [tools](tools/Cargo.toml) embeds the [profile](kb-profile/profile.toml). From the copied kit, run `cargo run --manifest-path tools/Cargo.toml -- /absolute/path/to/bundle`. The profile adds namespaced IDs, reciprocal references and editorial states. The stamp command also needs sha256sum. The upstream comparison uses curl, sha256sum and uv. Adapt the profile and host bindings if your document format differs.

The Python 3.11+ adapter reads the current directory's `project.toml`. Configure the knowledge, contract, service, test and kit roots, named contexts, allowed dependencies, evidence paths and vocabulary exclusions. The JSON evidence map is keyed by canonical ID. Each row gives owner, reciprocal links and relative evidence paths. A rule can name a Rust test and example pairs. A computation binds a rule, program and SHA-256.

Run `python3 kit/check.py trace` and use `impact` with an ID or evidence path. This adapter assumes a particular Rust domain and application layout. The optional `decisions`, `attest` and `verify` modes use a locked workspace, configured decision runner and bundle-supplied Python executor and verifier. The runner takes one ID and literal input and prints the result. Adapt those interfaces for other stacks. The receipt is unsigned local evidence.

Run `python3 kit/check.py extract` from a configured host with dependencies cached. It exercises an isolated build, valid and broken links and a trace lookup outside the original checkout. Structural tools check format and bindings. Agents judge meaning, omissions and readability. An identified person authorizes each human verification.
