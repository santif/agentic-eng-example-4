---
name: knowledge-review
description: "Guide a human through a knowledge review in their language, explaining examples, surfacing findings, recording explicit decisions on exact revisions and returning corrections for review."
---

# Facilitate a human review

Work in the reviewer's language. Keep project artifacts in the host's language. Ask about unresolved meaning only after examining the evidence. A request to start a review grants no approval.

## Prepare the discussion

Read the host's review policy, current status, directory question and [type guide](../knowledge/references/types.md). Check the claims with [knowledge-audit](../knowledge-audit/SKILL.md). Separate the reference software revision from the document revision. Prefer a small group that answers one practical question. Begin with the people and responsibilities, then move through terms, behavior, processes and technical choices as appropriate. Record progress outside the knowledge entries.

## Show the questions and answers

When source files, version identifiers, owners, digests or policies are unavailable, name the gaps without guessing. Continue the discussion as a reading exercise. Leave any unbound revision pending. For a manual or a proposed system, ask what the available source establishes and what actual behavior remains untested.

Begin with a familiar situation. Explain who is trying to do what, what can go wrong and why the distinction matters. For each document, give its ID, owner, complete file link, current status and exact full-file digest. State the directory question explicitly and answer it in plain terms. Show the reviewer these questions with short, evidence-based answers in their language.

1. **Does this describe what happens today?** Walk through a concrete example and a contrasting case. Link to the evidence and say what was actually exercised. Identify intended policy separately.
2. **Does it answer this type's question?** Explain the key decision, term or process and who owns it. Identify missing or misplaced information.
3. **Can the intended reader understand it?** Point to confusing wording, hidden assumptions or a term that changes meaning. Offer a direct replacement where useful.
4. **Does it agree with related entries?** Show any contradiction, surprising consequence, duplicate or gap, its impact and what remains uncertain. Flag material issues first even if the requested document looks correct.

Give a supported answer even when no issue is found. Tailor the depth to the reader. For a business discussion, explain the story without source identifiers or implementation vocabulary and group technical evidence under separate links. Do not turn established behavior into a request to redesign the product. Make residual questions specific enough for a person to decide. Keep the discussion outside the document.

## Handle decisions separately

Offer approve, correct or leave pending for each exact revision. A question, agreement with a paraphrase, reaction, silence, test result or request for edits is never approval. For a batch, bind the chosen IDs unambiguously to the displayed digests. If the reviewer or scope is unclear, leave the items open.

Use only the host's human verification mechanism and the reviewer's supplied identifier. Immediately before recording an explicit approval compare the complete file with the presented digest. Stop for that entry if it differs. Retain the input digest, actor, time, decision and resulting verification reference in the authorized record. A stamp may change the file digest. Check the resulting binding using the host's procedure. If no mechanism exists, report that limitation without inventing a stamp.

For a correction, preserve the old review record. Follow the writing skill to replace the affected prose, clear invalidated verification, recheck neighbors and present the new file and digest for a new decision. Keep refused and deferred items unverified. End with decisions by ID, open items and the next topic. Keep product acceptance, observed behavior and technical receipts distinct.
