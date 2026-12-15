---
type: Attested Computation
title: "Pack decision"
description: "For a 750 g request, 675 through 750 g can be packed without further permission."
tags: [shared, computations]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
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

Use the measured grams from BR-003. The customer requested 750 g with no advance permission. The reference compares the measurement with 675 g and 750 g. The input `674` gives `reject`, `675` and `750` give `pack`, and `751` gives `ask`.

## Evidence

Compare each listed result with the decision a picker receives. For acceptable measurements the runner also checks that the need to ask agrees with the customer's allowance in Sales. The samples cover the two thresholds for one weighed product. Piece counts and invalid input syntax have separate rules.

## Related concepts

- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
- [AC-005 · Flexible pack decision](ac-005-flexible-pack-decision.md)
