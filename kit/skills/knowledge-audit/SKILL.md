---
name: knowledge-audit
description: "Use agent judgment to compare a knowledge base with the actual system, find missing or contradictory coverage and test the writing against its intended readers. No human sign-off."
---

# Audit knowledge against a system

Establish the reference revision, configuration, actor, scope and available evidence. Name the corpus being assessed. A fact found only in a runbook can support a claim, but a reader may still need a definition or route to it in the knowledge base. Default to reporting findings. Edit only when authorized. Read the available manifest, knowledge index and relevant [type guide](../knowledge/references/types.md). Use the host impact index when available and current.

## Trace in both directions

Use the evidence the target project can supply. If limited to a manual, compare its claims and cases with the entries in both directions. Mark actual operation as unexamined. If there is no independent source, assess clarity and internal consistency and leave factual accuracy open.

1. **From the documents.** For each material claim, follow the responsible operation or query through actual decisions, adapters and presentation. Try to disprove it with an exception, another actor, a boundary, a retry or a different ordering. Compare tests and examples with the implementation. Record specific supporting paths or symbols. State when source inspection is the only evidence.
2. **From the system.** Independently inventory entry points, actor journeys, background actions, modes, integration consumers, stored states and failure paths. Find the primary document for each meaningful behavior. Look for unsupported promises, omissions, duplicates, obsolete terms and missing relationships. A trace map can only return entries someone mapped.
3. **From the reader.** Ask the directory question in the reader's language and try to answer it using the entry alone. Check authority, meaning, terminology and level of detail. Follow links as a person would. Locate any fact in the wrong type and suggest its proper home. Evaluate prose in context, without keyword bans, scores or scripted language checks.

Compare the terms actually exposed to readers, including statuses, errors and configuration choices. Look for one word with several meanings. Which plausible actions are unavailable? Check alternate entry points before stating a limitation. Distinguish an observed absence from a decision to exclude a feature.

Challenge each implication. Does meeting a prerequisite guarantee the result? Can an action be available in the interface and still be refused? Distinguish evidence that contradicts a claim from a source that simply never mentions it.

For a full baseline, account for each ID and each independently discovered capability. Keep a compact record outside the bundle with scope, status, evidence and uncertainty. Group IDs that share evidence, inspect the specifics of each and call out exceptions. If sampling, identify the sample and leave the rest unassessed. Separate implemented behavior, intended policy, measured observations and inference. Do not turn a conflict into a new requirement or hide a product defect.

When several authors are active, identify the revision examined, report dependencies between assignments and reconcile shared terms and links on a settled tree before drawing a conclusion.

## Deliver

Lead with material findings. For each, give the claim or gap, evidence, concrete consequence, proposed disposition and confidence limits. A clean finding needs a supporting example too. Identify unexamined areas explicitly. Use [knowledge](../knowledge/SKILL.md) for corrections. Recheck changed claims and neighbors. Use a fresh reader with an ordinary task when possible. Pass the evidence to [knowledge-review](../knowledge-review/SKILL.md) for the human discussion. Machine checks, agreement among agents and coverage counts cannot establish human approval or exhaustive correctness.
