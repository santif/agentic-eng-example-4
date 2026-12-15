# Aggregates

**What must stay consistent together?** Identify the business object, the facts it controls and what must remain true when those facts change. Explain what a competing change could invalidate. Leave table layouts to storage documentation.

- [AGG-001 · Catalogue offer](agg-001-catalogue-offer.md) - One product owns its price, unit, publication and version.
- [AGG-002 · Customer basket](agg-002-customer-basket.md) - The account owns a versioned selection.
- [AGG-003 · Commercial order](agg-003-commercial-order.md) - Frozen terms, proposal history, reported packs and settlement belong to one customer.
- [AGG-004 · Preparation](agg-004-preparation.md) - A preparation owns its assignment, lease accounting, pack states and submission revision.
