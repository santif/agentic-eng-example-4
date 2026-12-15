---
name: knowledge-audit
description: "Use agent judgment to compare a knowledge base with the actual system, find missing or contradictory coverage and test the writing against its intended readers. No human sign-off."
---

# Audit knowledge against a system

Establish the reference revision, configuration, actor, scope and available evidence. Default to reporting findings. Edit only when authorized. Read the manifest, knowledge index and the relevant [type guide](../knowledge/references/types.md). Use the host impact index as a starting point.

## Trace in both directions

1. **From the documents.** For each material claim, follow the responsible operation or query through actual decisions, adapters and presentation. Try to disprove it with an exception, another actor, a boundary, a retry or a different ordering. Compare tests and examples with the implementation. Record specific supporting paths or symbols. State when source inspection is the only evidence.
2. **From the system.** Independently inventory entry points, actor journeys, background actions, modes, integration consumers, stored states and failure paths. Find the primary document for each meaningful behavior. Look for unsupported promises, omissions, duplicates, obsolete terms and missing relationships. A trace map can only return entries someone mapped.
3. **From the reader.** Ask the directory question in the reader's language and try to answer it using the entry alone. Check authority, meaning, terminology and level of detail. Follow links as a person would. Locate any fact in the wrong type and suggest its proper home. Evaluate prose in context, without keyword bans, scores or scripted language checks.

For a full baseline, account for each ID and each independently discovered capability. Keep a compact coverage record outside the bundle with scope, status, evidence and remaining uncertainty. Separate implemented behavior, intended policy, measured observations and inference. Do not turn a conflict into a new requirement or hide a product defect.

## Deliver

Lead with material findings. For each, give the claim or gap, evidence, concrete consequence, proposed disposition and confidence limits. A clean finding needs a supporting example too. Identify unexamined areas explicitly. Use [knowledge](../knowledge/SKILL.md) for corrections. Recheck changed claims and neighbors. Use a fresh reader with an ordinary task when possible. Pass the evidence to [knowledge-review](../knowledge-review/SKILL.md) for the human discussion. Machine checks, agreement among agents and coverage counts cannot establish human approval or exhaustive correctness.
