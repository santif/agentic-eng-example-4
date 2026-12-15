# Aggregates

**What must stay consistent together?** Identify the business object, the facts it controls and what must remain true when those facts change. Explain what a competing change could invalidate. Leave table layouts to storage documentation.

- [AGG-001 · Catalogue offer](agg-001-catalogue-offer.md) - An offer keeps the current selling terms and publication status of one product together.
- [AGG-002 · Customer basket](agg-002-customer-basket.md) - One customer's basket has one version covering all selected products.
- [AGG-003 · Commercial order](agg-003-commercial-order.md) - One order holds the customer's terms, weight decisions, reported items and final result.
- [AGG-004 · Preparation](agg-004-preparation.md) - A single preparation coordinates who can work, which items are complete and what Sales is checking.
