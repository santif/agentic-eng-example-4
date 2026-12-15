---
type: Aggregate
title: "Preparation"
description: "A preparation owns its assignment, lease accounting, pack states and submission revision."
tags: [fulfillment, aggregates]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "AGG-004"
x-spec-owner: "Fulfillment"
---
# AGG-004 · Preparation

## Consistency boundary

A preparation owns its assignment, lease accounting, pack states and submission revision. Commands check the version before acting on a line.

## Related concepts

- [C-008 · Preparation](../concepts/c-008-preparation.md)
- [C-009 · Assignment](../concepts/c-009-assignment.md)
- [BR-002 · Exclusive assignment](../rules/br-002-exclusive-assignment.md)
- [BR-003 · Pack suitability](../rules/br-003-pack-suitability.md)
- [SM-003 · Pack lifecycle](../states/sm-003-pack-lifecycle.md)
- [SM-004 · Preparation lifecycle](../states/sm-004-preparation-lifecycle.md)
- [ADR-010 · Domain-driven functional modeling](../decisions/adr-010-domain-driven-functional-modeling.md)
- [WF-011 · Start Preparation](../workflows/wf-011-start-preparation.md)
- [WF-012 · Claim Preparation](../workflows/wf-012-claim-preparation.md)
- [WF-013 · Take Over Preparation](../workflows/wf-013-take-over-preparation.md)
- [WF-014 · Release Preparation](../workflows/wf-014-release-preparation.md)
- [WF-015 · Record Pack](../workflows/wf-015-record-pack.md)
- [WF-016 · Omit Line](../workflows/wf-016-omit-line.md)
- [WF-017 · Withdraw Pack](../workflows/wf-017-withdraw-pack.md)
- [WF-018 · Submit Preparation](../workflows/wf-018-submit-preparation.md)
- [WF-019 · Apply Weight Decision](../workflows/wf-019-apply-weight-decision.md)
- [WF-020 · Reopen Line](../workflows/wf-020-reopen-line.md)
- [WF-021 · Close Preparation](../workflows/wf-021-close-preparation.md)
