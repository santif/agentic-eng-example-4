---
type: Reaction
title: "Observe consent"
description: "Triggered by WeightProposalOpened or WeightProposalResolved."
tags: [shared, reactions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "R-006"
x-spec-owner: "Shared"
---
# R-006 · Observe consent

## Trigger

Published integration event IE-007 · WeightProposalOpened v1 or IE-008 · WeightProposalResolved v1.

## Effect

When enabled, start one observer for the order, line and version. Claim a private signal, reread Sales, wait for remaining time and recheck on wake. A wake can request expiry only.

## Delays and duplicates

Replay of a previously settled opening needs no wait. A late signal never determines the commercial result. The scheduled scan stays active. Remember observed openings beyond completion so duplicate events cannot restart an observer after its active uniqueness lock has expired.

## Related concepts

- [ADR-004 · Scheduled expiry and durable waits](../decisions/adr-004-scheduled-expiry-and-durable-waits.md)
- [EV-007 · WeightProposalOpened](../events/ev-007-weightproposalopened.md)
- [EV-008 · WeightProposalResolved](../events/ev-008-weightproposalresolved.md)
- [FR-009 · Recover live views](../requirements/fr-009-recover-live-views.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [IE-007 · WeightProposalOpened v1](../integration-events/ie-007-weightproposalopened-v1.md)
- [IE-008 · WeightProposalResolved v1](../integration-events/ie-008-weightproposalresolved-v1.md)
- [QRY-004 · GetProposal](../queries/qry-004-getproposal.md)
