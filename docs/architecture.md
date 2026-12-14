# Architecture and event delivery

## System context

A customer shops for pickup, a merchandiser publishes offers and a picker prepares orders. They share the shop origin. A customer can also use an API client. Keycloak is the external identity authority, provisioned locally. It signs tokens and sends logout signals. The shop owns baskets, agreed terms, decisions, preparation and the receipt. It has no payment processor or notification inbox.

## Containers and trust boundaries

The browser receives HTML from Laravel and runs the local JavaScript bundle. HTTPS and WSS terminate at a loopback ingress that checks socket admission and ongoing authorization. The ingress forwards web and bearer requests to the web process, authorized sockets to Reverb and identity traffic to Keycloak on a separate origin. Laravel broadcasts from the integration process to the private Reverb listener. A notification causes an authorized HTTP read.

PostgreSQL holds Sales and Fulfillment in separate schemas and the framework and Keycloak in separate databases. Redis holds web authority, queue and lock state. JetStream durably distributes integration events. A single compiled application supplies four independently operated roles. Contexts are Rust modules inside the processes that need them. The web process never makes a private HTTP call to a business service or broker publication on the request path.

| Responsibility | Entry point | Durable work |
| --- | --- | --- |
| Web | `serve` | HTML and JSON, Laravel sessions, access checks and typed application calls |
| Integration | `delivery:work` | Outbox leases, JetStream pull consumers, immediate broadcasting and optional workflow start or resume |
| Scheduling | `schedule:run` followed by `schedule:work` | Due proposal checks every second, identity work every ten seconds, delivery health and workflow maintenance |
| Queue | `queue:work` | Isolated session checks and workflow advancement |

## From checkout to picking

1. Web validates the actor, input and operation. Sales locks its own state, checks the canonical command and reads the database clock. The pure decision consumes an explicit timestamp. A refusal rolls back. A successful placement commits its state, command result and `OrderPlaced` envelope together.
2. The integration worker claims an available row for five seconds with a lease token and a skip-locked query. It publishes to `shop.sales` or `shop.fulfillment` using the stable event ID and marks the row published only after broker confirmation. A lost confirmation can cause redelivery.
3. A replica serving the Fulfillment durable subscription applies the event. The inbox key, new preparation and its outgoing events commit together. Acknowledge the message only afterwards. Replicas share consumer names. Live delivery, workflow observation and the inverse business direction have independent positions.
4. Subsequent messages freeze, resolve and settle each line. Withdrawal can arrive before measurement. A tombstone prevents reopening that version. Fulfillment submits a revision with a complete packed snapshot. Sales checks the quantities against frozen terms and issues a correction or finalizes pickup. Late messages cannot reopen the final receipt.

The two service crates share wire types and a generic SQLx adapter. Each has its own schema, credentials, migration and history. Each holds one JSONB state document per store context, plus relational inbox, command and outbox tables and typed projections. PostgreSQL NUMERIC stores offer prices, excess measurements and receipt totals. The pure domain and API preserve exact decimal values as strings. This serializes writes inside a context, simplifies race tests and limits throughput and history size. Partition by aggregate with explicit version checks before increasing store size.

## Time and background work

Sales evaluates the stored deadline at serialization. Expiry wins at equality. A scheduled pass selects up to 64 due rows using an indexed deadline. Recovery repeats the same idempotent operation. Locks limit overlapping dispatch. Application operations still enforce business invariants after duplicate execution.

Laravel jobs carry opaque session handles. The queue uses Redis database 2, sessions and live metadata database 0 and cache locks database 1. The framework database holds technical workflow and failure records. The optional observer claims a proposal-specific token, reads Sales in a recorded step, waits only for the remaining time and rereads the outcome on wake. The [opening ledger](../services/support/src/observation.rs) survives workflow completion and framework pruning. A unique insert serializes starts per proposal. A recorded workflow attribute lets a retry find a run already created before an interrupted ledger commit. Recovery of that narrow gap depends on retaining the workflow record until the retry. A committed resolution is the only resume signal. The scheduler remains active throughout. The workflow can request an expiry check, never an approval.

See [the operations catalogue](../kb/operations/index.md), [event contract](../contracts/events.schema.json) and [adoption assessment](adoption.md).

## Dependency boundaries

Each context has three crates. The domain has only data and functions. The application defines typed operations using [repository ports](../services/ports/src/lib.rs). Its transaction closure receives state, authoritative time and an identity. The infrastructure adapter implements those ports, owns the schema migration and builds the relational projections. [Sales](../services/sales/infra/src/lib.rs) and [Fulfillment](../services/fulfillment/infra/src/lib.rs) use separate PostgreSQL connections. The composition root wires those adapters into the services. The [delivery interface](../services/support/src/delivery.rs) exposes leases, metrics and replay without giving the Laravel application a SQL pool.

Commands, typed refusals, pack states and outcomes constrain the functional decision paths. A task derives its current pack state from stored fields for compatibility with recorded state. Missing required facts still need explicit checks at command and event boundaries. An approved pack updates the estimate before a packing update. A final amount requires a complete, validated submission.

Shared wire types describe contract version 1. Every event declares its producer and the schema constrains the event type by source. Delivery compares the broker subject with the claimed source. Store the raw bytes and sequence when a message cannot be decoded, and keep the other activities running. Transient failures of decoded events retry before isolation. Only remove a failed or rejected record after a successful targeted replay.

A correction preserves the previous pack in the preparation history. Sales marks an outstanding rejected submission as delayed and sends a customer refresh. Fulfillment reopens only the flagged line. The next full submission carries a higher revision.
