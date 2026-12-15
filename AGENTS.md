# Working on The Shop

Use English for all project artifacts. Keep work local. Obtain explicit permission for commits or publication. Start with [flow](kit/skills/flow/SKILL.md), [the knowledge index](kb/index.md) and the [project manifest](project.toml). Use `make impact ID=FR-008` or supply an evidence path to retrieve the smallest affected set. Follow its operation, rule, reaction and contract links. The [engineering guide](docs/engineering.md) maps these steps to commands.

Read the directory index for the intended reader and question. Use [knowledge](kit/skills/knowledge/SKILL.md) to write, [knowledge-audit](kit/skills/knowledge-audit/SKILL.md) to check language and actual behavior in both directions, and [knowledge-review](kit/skills/knowledge-review/SKILL.md) to guide a human through exact revisions. Replace inaccurate wording directly. Keep findings and review progress outside the KB.

Record new product or architectural decisions with the owner before changing their meaning. For a known defect first reproduce the agreed example. Change knowledge, contract, test and implementation together when the meaning changes. Clear outdated approvals. Never synthesize human sign-off or independent observations.

Follow the command or query from the owning context. Use the workflow and state entries for writes, and the read model for queries. Pass time and facts explicitly into pure decisions. Keep local facts distinct from versioned integration events. Each context owns transactions, events and tables. Route browser and API commands through the same operations. Keep the kit portable. Application-specific guidance lives under `app/.agents/skills`. Consult version-matched Laravel Rust documentation for framework changes.

Run `make check` and `make okf-upstream` before handoff. Use `make attest` followed by `make verify-receipt` on an unchanged tree. See [operations](docs/operations.md) before live tests. Full acceptance controls host processes and changes test data. Use an isolated disposable stack. Keep deterministic receipts, browser evidence and explicit human decisions separate.
