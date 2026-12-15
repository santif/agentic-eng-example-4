---
type: Quality Attribute
title: "Accessible interaction"
description: "Target WCAG 2.2 AA for the shopping and staff journeys, including recovery from errors."
tags: [shared, quality]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:03:27Z" }
x-spec-id: "QA-004"
x-spec-owner: "Shared"
---
# QA-004 · Accessible interaction

## Target

Customers, merchandisers and pickers should be able to complete the critical journeys with a keyboard, touch and assistive technology. Target WCAG 2.2 AA. A failed action should be understandable and leave the person able to recover.

## Measurement procedure

Check the market, catalogue, decision, picking, receipt and conflict states with the browser accessibility scanner. Expect zero reported violations. Test keyboard-only product creation and withdrawal, search results, recovery links, focus after a refused weight and draft preservation during a conflict.

At 360 pixels wide and at 200% desktop zoom, check wrapping and horizontal overflow with long product names. Enable reduced motion and check transitions. Have a person repeat the journeys with touch, keyboard and a screen reader. Include signed-out, denied, missing, changed-price and unfulfilled views. Record the browser, assistive technology, blockers and help needed with the observations. Scanning selected pages cannot establish overall conformance.

## Related concepts

- [ADR-008 · Server-rendered workspaces](../decisions/adr-008-server-rendered-workspaces.md)
- [ADR-009 · Independent evidence](../decisions/adr-009-independent-evidence.md)
- [UX-001 · Mobile market](../design/ux-001-mobile-market.md)
- [UX-002 · Catalogue editor](../design/ux-002-catalogue-editor.md)
- [UX-003 · Picking workspace](../design/ux-003-picking-workspace.md)
- [UX-004 · Consent and receipt](../design/ux-004-consent-and-receipt.md)
