---
type: Attested Computation
title: "Pickup total"
description: "Price the actual grapes at $4.50 per kg and add one $2.00 avocado."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:55:13Z" }
runtime: python
parameters: [{"name": "value", "type": "string", "required": true}]
computation: "/references/ac-004.py"
executor: {"resource": "/references/execute.py", "receipt": ["id", "value", "artifact", "result"]}
attester: {"resource": "/references/verify.py"}
x-spec-id: "AC-004"
x-spec-owner: "Shared"
---
# AC-004 · Pickup total

## Binding

Use the grams in BR-005. Multiply by 4.50, divide by 1,000, round the line half up to cents and add 2.00. For `810` the grapes cost $3.645 before rounding, so the result is `5.65`. For `0` the avocado alone gives `2.00`.

## Evidence

Compare the reference calculation with the production line amount plus the fixed avocado price. The result answers a pricing question. It assumes that the pack can be supplied and that any required permission was obtained.

## Related concepts

- [BR-005 · Settlement](../rules/br-005-settlement.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
