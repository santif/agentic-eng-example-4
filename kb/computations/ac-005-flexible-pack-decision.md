---
type: Attested Computation
title: "Flexible pack decision"
description: "With the five percent allowance a 750 g request permits up to 787 g, worth $3.54 at $4.50 per kg."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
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

Use the literal value in BR-007. For a weight in grams, the lower limit is 675 and the upper limit is 750 × 1.05. The input `787` gives `pack` and `788` gives `ask`. For `maximum`, take the greatest whole weight within the allowance, price 787 g at $4.50 per kg and round half up to cents. The result is `3.54`.

## Evidence

Compare the weight samples with the packing decision and the allowance in Sales. Compare the special input with the maximum price calculation. The listed weights exercise accepted and excess packs. The separate default case in AC-003 also covers a pack below the lower limit.

## Related concepts

- [BR-007 · Advance consent](../rules/br-007-advance-consent.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
- [AC-003 · Pack decision](ac-003-pack-decision.md)
