---
type: Attested Computation
title: "Consent deadline"
description: "An approval at exactly ten minutes expires."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:55:13Z" }
runtime: python
parameters: [{"name": "value", "type": "string", "required": true}]
computation: "/references/ac-001.py"
executor: {"resource": "/references/execute.py", "receipt": ["id", "value", "artifact", "result"]}
attester: {"resource": "/references/verify.py"}
x-spec-id: "AC-001"
x-spec-owner: "Shared"
---
# AC-001 · Consent deadline

## Binding

Use the elapsed milliseconds in BR-004 as the literal input. The proposal opens at zero. The action is an approval. At `599999` the result is `Approved`. At `600000` and `600001` it is `Expired`.

## Evidence

The reference compares the elapsed time with 600,000. The decision runner calls the production deadline decision with the same clock reading. The examples assume a pending proposal and do not exercise contention or the delay before a worker finds it.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
