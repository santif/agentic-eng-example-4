---
type: Architecture Decision Record
title: "Independent evidence"
description: "An author cannot award human approval to an implementation or a generated specification."
tags: [shared, decisions]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T19:52:42Z" }
x-spec-id: "ADR-009"
x-spec-owner: "Shared"
---
# ADR-009 · Independent evidence

## Context

An author cannot award human approval to an implementation or a generated specification.

## Decision

Keep OKF definitions, executable contracts, repeatable computations, live evidence and named human decisions separately addressable. Use an extractable project-neutral kit.

## Alternative considered

One overall green status would conceal missing evidence. Storing mutable working drafts as policy would make reconstruction ambiguous.

## Consequences and review trigger

Trace links require maintenance. A local receipt binds the working tree. Human trust and independent review require separate records.

## Related concepts

- [GOV-001 · Authoring and evidence](../governance/gov-001-authoring-and-evidence.md)
- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
