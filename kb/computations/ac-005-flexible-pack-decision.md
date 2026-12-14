---
type: Attested Computation
title: "Flexible pack decision"
description: "Whole grams offered against 750 g with advance permission."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T20:18:04Z" }
runtime: python
parameters: [{"name": "value", "type": "string", "required": true}]
computation: "/references/ac-005.py"
executor: {"resource": "/references/execute.py", "receipt": ["id", "value", "artifact", "result"]}
attester: {"resource": "/references/verify.py"}
x-spec-id: "AC-005"
x-spec-owner: "Shared"
---
# AC-005 · Flexible pack decision

## Binding

Whole grams offered against 750 g with advance permission. Use maximum to obtain the highest authorized price at $4.50 per kilogram. Bind the string parameter value to one input in the linked rule table. Keep the exact spelling. Execute the declared program with Python in isolated mode. Compare its standard output with both the expected result and the domain decision.

## Evidence

The executor records the program digest, argument and result. The verifier reconstructs the artifact and repeats the calculation against the unchanged bundle. The project separately binds all files, the compiled decision runner and the verified examples. This is local reproducibility, with human approval recorded independently.

## Related concepts

- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
