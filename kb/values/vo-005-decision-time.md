---
type: Value Object
title: "Decision time"
description: "The authoritative instant for a business decision, in milliseconds."
tags: [shared, values]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "VO-005"
x-spec-owner: "Shared"
---
# VO-005 · Decision time

## Meaning and construction

For a write, the store samples the database clock after obtaining exclusive access to the affected record. The decision uses whole milliseconds since the Unix epoch. Two actions with the same millisecond still take effect in the order in which they gain access.

A browser countdown or queue indication can prompt action. Sales rechecks the deadline when deciding and Fulfillment rechecks takeover eligibility when the picker acts.

## Related concepts

- [BR-004 · First resolution](../rules/br-004-first-resolution.md)
- [C-006 · Weight proposal](../concepts/c-006-weight-proposal.md)
- [WF-005 · Answer Weight Proposal](../workflows/wf-005-answer-weight-proposal.md)
- [WF-006 · Expire Weight Proposal](../workflows/wf-006-expire-weight-proposal.md)
- [C-017 · Command acknowledgment](../concepts/c-017-command-acknowledgment.md)
