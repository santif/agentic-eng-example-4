---
type: Value Object
title: "Proposal identity"
description: "Order, product line and measurement version identify one decision."
tags: [shared, values]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:49:45Z" }
x-spec-id: "VO-004"
x-spec-owner: "Shared"
---
# VO-004 · Proposal identity

## Meaning and construction

The order reference, product reference and positive measurement version together identify one attempt. Version 2 of the same product on another order is unrelated. Reweighing after withdrawal gives the replacement its own version even when the weight is identical.

## Related concepts

- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [QRY-004 · GetProposal](../queries/qry-004-getproposal.md)
- [CMD-008 · WithdrawProposal](../commands/cmd-008-withdrawproposal.md)
