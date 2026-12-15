---
type: Domain Event
title: "WithdrawalRequested"
description: "The assignee asked to cancel a frozen version."
tags: [fulfillment, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-006"
x-spec-owner: "Fulfillment"
---
# EV-006 · WithdrawalRequested

## Business fact

The assignee asked to cancel a frozen version. Resolve against the same Sales deadline and first-answer rule. Keep the pack frozen pending the reply.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [R-002 · Open or withdraw a proposal](../reactions/r-002-open-or-withdraw-a-proposal.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-011 · Withdraw a pack](../operations/uc-011-withdraw-a-pack.md)
- [IE-006 · WithdrawalRequested v1](../integration-events/ie-006-withdrawalrequested-v1.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
