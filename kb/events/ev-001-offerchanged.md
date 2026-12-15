---
type: Domain Event
title: "OfferChanged"
description: "A product was created or its terms or publication changed."
tags: [sales, events]
status: draft
generated: { by: "agent:codex", at: "2026-12-14T23:57:59Z" }
x-spec-id: "EV-001"
x-spec-owner: "Sales"
---
# EV-001 · OfferChanged

## Business fact

A product was created or its terms or publication changed. Catalogue and eligible shopping views must reread the published selection. Never infer a price from this signal.

## Publication

The workflow returns this local fact. Its owner maps it to the integration contract before the transactional outbox write.

## Related concepts

- [C-015 · Integration envelope](../concepts/c-015-integration-envelope.md)
- [FR-001 · Manage catalogue](../requirements/fr-001-manage-catalogue.md)
- [R-008 · Refresh authorized views](../reactions/r-008-refresh-authorized-views.md)
- [UC-006 · Edit an offer](../operations/uc-006-edit-an-offer.md)
- [IE-001 · OfferChanged v1](../integration-events/ie-001-offerchanged-v1.md)
- [WF-001 · Edit Offer](../workflows/wf-001-edit-offer.md)
