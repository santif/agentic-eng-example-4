---
type: Architecture Decision Record
title: "Independent evidence"
description: "Reproducible checks, observations and explicit human decisions carry different evidence."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:57:01Z" }
x-spec-id: "ADR-009"
x-spec-owner: "Shared"
---
# ADR-009 · Independent evidence

## Context

Being able to reproduce a computation does not establish that a person accepts its meaning.

## Decision

Keep OKF definitions, executable contracts, repeatable computations, live evidence and named human decisions separately addressable. Use an extractable project-neutral kit.

## Alternative considered

One overall green status would conceal missing evidence. Storing mutable working drafts as policy would make reconstruction ambiguous.

## Consequences and review trigger

Trace links require maintenance. A local evidence receipt binds the covered source files. Human trust and independent review require separate records. Reconsider the trust model before relying on receipts from another machine.

## Related concepts

- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
