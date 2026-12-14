---
type: Attested Computation
title: "Pack decision"
description: "Whole grams offered against 750 g without advance permission."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
runtime: python
parameters: [{"name": "value", "type": "string", "required": true}]
computation: "/references/ac-003.py"
executor: {"resource": "/references/execute.py", "receipt": ["id", "value", "artifact", "result"]}
attester: {"resource": "/references/verify.py"}
x-spec-id: "AC-003"
x-spec-owner: "Shared"
---
# AC-003 · Pack decision

## Binding

Whole grams offered against 750 g without advance permission. Bind the string parameter value to one input in the linked rule table. Keep the exact spelling. Execute the declared program with Python in isolated mode. Compare its standard output with both the expected result and the domain decision.

## Evidence

The executor records the program digest, argument and result. The verifier reconstructs the artifact and repeats the calculation against the unchanged bundle. The project separately binds all files, the compiled decision runner and the verified examples. This is local reproducibility, with human approval recorded independently.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
