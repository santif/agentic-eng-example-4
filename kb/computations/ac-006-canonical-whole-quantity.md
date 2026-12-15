---
type: Attested Computation
title: "Canonical whole quantity"
description: "Equivalent whole quantities produce one spelling and out-of-range or fractional values are rejected."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:55:13Z" }
runtime: python
parameters: [{"name": "value", "type": "string", "required": true}]
computation: "/references/ac-006.py"
executor: {"resource": "/references/execute.py", "receipt": ["id", "value", "artifact", "result"]}
attester: {"resource": "/references/verify.py"}
x-spec-id: "AC-006"
x-spec-owner: "Shared"
---
# AC-006 · Canonical whole quantity

## Binding

Use each literal string in BR-008 without rewriting it. The reference reads the decimal and requires a whole number from zero through 1,000,000. For example, `0450.00` and `45e1` both give `450`. The strings `450.1`, `1000001` and `-1` give `reject`.

## Evidence

Compare the reference with the production decimal parser at zero decimal places. The executor accepts only listed strings. The comparison does not cover arbitrary syntax, size limits, every exponent or whether a particular operation accepts zero.

## Related concepts

- [BR-008 · Decimal input](../rules/br-008-decimal-input.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
