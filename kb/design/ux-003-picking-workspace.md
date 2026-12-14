---
type: Interaction Design
title: "Picking workspace"
description: "Make the next physical action and authority clear on a tablet."
tags: [fulfillment, design]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T20:39:57Z" }
x-spec-id: "UX-003"
x-spec-owner: "Fulfillment"
---
# UX-003 · Picking workspace

## Interaction

Make the next physical action and authority clear on a tablet.

## Review scenario

Show queue age and summary before claim. Keep units and primary action visible after claim. Distinguish frozen, withdrawal requested, approved and omitted. Other lines remain usable. Provide deliberate controls for release, takeover and omission. Show pending confirmation until Sales responds. Show remaining lines and disable completion until every line has a pack or omission. Preserve edits to the next line while the preceding one saves. Return keyboard focus to a refused quantity. A released task can indicate prior progress without disclosing its contents before claim.

## Related concepts

- [ADR-008 · Server-rendered workspaces](../decisions/adr-008-server-rendered-workspaces.md)
- [FR-003 · Assign preparation](../requirements/fr-003-assign-preparation.md)
- [FR-004 · Supply actual quantities](../requirements/fr-004-supply-actual-quantities.md)
- [QA-004 · Accessible interaction](../quality/qa-004-accessible-interaction.md)
