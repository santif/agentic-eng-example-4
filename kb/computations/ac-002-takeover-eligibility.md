---
type: Attested Computation
title: "Takeover eligibility"
description: "An assigned open preparation becomes eligible for takeover at 900,000 ms of counted inactivity."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:55:13Z" }
runtime: python
parameters: [{"name": "value", "type": "string", "required": true}]
computation: "/references/ac-002.py"
executor: {"resource": "/references/execute.py", "receipt": ["id", "value", "artifact", "result"]}
attester: {"resource": "/references/verify.py"}
x-spec-id: "AC-002"
x-spec-owner: "Shared"
---
# AC-002 · Takeover eligibility

## Binding

Use the counted idle milliseconds in BR-002. The decision runner starts an open preparation at zero and sets its picker. There are no pending decisions in the fixture. The reference compares the input with 900,000. At `899999` the result is `denied`. At `900000` and `900001` it is `eligible`.

## Evidence

Compare the result with the production eligibility calculation. The fixture assumes waiting time has already been excluded. It does not exercise overlapping waits, the identity of the next picker or the right to edit a submitted preparation.

## Related concepts

- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
