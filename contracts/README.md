# Contracts

The customer API accepts JSON with bearer authentication and a fresh idempotency key per intent. Use the returned basket version. Set quantity zero to remove. A changed price requires refresh followed by another placement. Read the order again after answering to observe the serialized result.

Integration messages use the event schema. The two stream subjects are shop.sales and shop.fulfillment. Each context enforces one result per actor, operation and key, one application per consumer and event ID and one outbox envelope per event. See the shared [transaction tables](../services/support/src/schema.sql) and the [Sales](../services/sales/application/migrations/001.sql) and [Fulfillment](../services/fulfillment/application/migrations/001.sql) projections. Live hints are session-specific and carry only a source and revision.

The [storage contract](storage.json) specifies required columns and primary keys. Additional columns are allowed. Run `make test-storage` against a running instance to check the installed schemas under each context's own credentials, compare prices and receipts with the authoritative documents, and verify envelope identities and whole-gram measurements.
