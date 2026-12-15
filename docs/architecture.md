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
4. Subsequent messages freeze, resolve and settle each line. Withdrawal can arrive before measurement. Sales remembers that terminal version without a measurement or deadline. It cannot reopen, and the customer never sees a fictitious zero-gram proposal. Fulfillment submits a revision with a complete packed snapshot. Sales checks the quantities against frozen terms and issues a correction or finalizes pickup. Late messages cannot reopen the final receipt.

The two service crates share wire types and a generic SQLx adapter. Each has its own schema, credentials, migration and history. Each holds one JSONB state document per store context, plus relational inbox, command and outbox tables and typed projections. PostgreSQL NUMERIC stores offer prices, excess measurements and receipt totals. The pure domain and API preserve exact decimal values as strings. This serializes writes inside a context, simplifies race tests and limits throughput and history size. Partition by aggregate with explicit version checks before increasing store size.

## Time and background work

Sales evaluates the stored deadline at serialization. Expiry wins at equality. A scheduled pass selects up to 64 due rows using an indexed deadline. Recovery repeats the same idempotent operation. Locks limit overlapping dispatch. Application operations still enforce business invariants after duplicate execution.

Laravel jobs carry opaque session handles. The queue uses Redis database 2, sessions and live metadata database 0 and cache locks database 1. The framework database holds technical workflow and failure records. The optional observer claims a proposal-specific token, reads Sales in a recorded step, waits only for the remaining time and rereads the outcome on wake. The [opening ledger](../services/support/src/observation.rs) survives workflow completion and framework pruning. A unique insert serializes starts per proposal. A recorded workflow attribute lets a retry find a run already created before an interrupted ledger commit. Recovery of that narrow gap depends on retaining the workflow record until the retry. A committed resolution is the only resume signal. The scheduler remains active throughout. The workflow can request an expiry check, never an approval.

See [the operations catalogue](../kb/operations/index.md), [event contract](../contracts/events.schema.json) and [adoption assessment](adoption.md).

## Domain-driven functional modeling

Read [the design decision](../kb/decisions/adr-010-domain-driven-functional-modeling.md) alongside [the workflow catalogue](../kb/workflows/index.md). A workflow describes one business decision, from an intent and known facts to a refusal or a new state and local facts. A ten-minute wait spans several decisions. Sales persists the outstanding proposal, so a later answer, withdrawal or clock tick can resolve it even with the optional Laravel observer disabled.

Scott Wlaschin's *Domain Modeling Made Functional* describes bounded contexts, workflows as functions, explicit effects and translation at boundaries in chapters 3 and 7–12. His subsequent [discussion of error handling](https://fsharpforfunandprofit.com/posts/against-railway-oriented-programming/) limits where a chain of results helps. His [pipeline talk](https://speakerdeck.com/swlaschin/pipeline-oriented-programming) continues to use composition. Here the steps use normal Rust functions, pattern matching and narrow error types where the caller can act on a refusal. Database and transport failures take a separate operational path.

### Follow a customer's answer

1. The authenticated adapter supplies actor and idempotency key separately from the [submitted data](../services/sales/application/src/commands.rs). The [Sales service](../services/sales/application/src/lib.rs) constructs an answer with a proposal identity and an explicit choice.
2. The order write port supplies just the order and database time to [the pure workflow](../services/sales/domain/src/workflows/answer.rs). It hides another customer's order, requires a pending proposal, checks the exact deadline and returns a resolved order, outcome and fact. The type of the intermediate pending proposal prevents running the deadline step on a settled proposal.
3. Sales commits a [receipt](../services/ports/src/lib.rs) and outgoing message with the change. The receipt acknowledges the write. Its public answer vocabulary is limited to approval, decline and expiry. A withdrawal is an internal reaction. An answer includes the actual outcome so a late approval can report expiry. A replay returns the same result. [ListMyOrders](../kb/queries/qry-003-listmyorders.md) loads only the owner's orders on the orders tab. The full shop query reuses the same projection.
4. The [Sales translator](../services/sales/application/src/integration.rs) maps a local fact to the versioned contract. The [Fulfillment translator](../services/fulfillment/application/src/integration.rs) constructs its own command. The [preparation workflow](../services/fulfillment/domain/src/workflows/reactions.rs) applies that command without importing Sales. A live notification only asks an authorized client to read again.

### Where the code belongs

| Concern | Location and constraint |
| --- | --- |
| Business vocabulary, states, local facts and decisions | Each context's domain crate depends only on the [shared values](../services/kernel/src/lib.rs) and decimal arithmetic. Only jointly governed concepts belong in the kernel. |
| Commands, query results, translation and required capabilities | The application crate owns these interfaces. Its write ports cover an offer, a basket with catalogue lookup, an order or a preparation. Its read ports return scoped views. |
| Transactions, snapshots, projections and query SQL | [Sales](../services/sales/infra/src/lib.rs) and [Fulfillment](../services/fulfillment/infra/src/lib.rs) own separate adapters and migrations. They reuse [transaction plumbing](../services/support/src/lib.rs). |
| HTTP, authorization, scheduling, queueing and live audiences | The Laravel application composes services and adapters. The [delivery interface](../services/support/src/delivery.rs) exposes leases, metrics and replay without handing a SQL pool to a request handler. |

Separate read and write models use the same business database with a schema per context. Sales filters baskets and orders by customer in [the read adapter](../services/sales/infra/src/reads.rs). [Picker reads](../services/fulfillment/infra/src/reads.rs) expose work details only to the assignee. Reads never expire proposals or advance a version. The aggregate passed to a decision is smaller than the current persistence unit. Moving to independent rows requires explicit rules for consistent checkout, command replay and event ordering.

### Compatibility at the boundaries

- [Order snapshots](../services/sales/infra/src/storage.rs) and [preparation snapshots](../services/fulfillment/infra/src/storage.rs) keep the existing JSON format. Within a decision, an order, proposal, preparation or pack has one state at a time. A correction preserves the previous pack in preparation history and reopens only the flagged line. Sales shows a delay until the next valid submission.
- [Picker forms](../services/fulfillment/application/src/commands.rs) accept only fields for the requested action. Missing quantities and unrelated fields such as a line on a claim return 422. A zero quantity requests omission and still needs a valid reason. The original canonical form remains the identity for idempotent replay. The internal picker view omits unused storage metadata.
- [Version 1 payloads](../services/messages/src/v1.rs) have explicit conversions and [examples](../contracts/event-examples.json). Delivery checks the subject and producer. Consumers validate version, producer and payload before ignoring an unrelated event without an inbox write. A repeated placement of the same order leaves the existing preparation and claim intact and emits no second assignment.
- Delivery retains raw bytes and sequence numbers on decoding failure. A transient failure after decoding retries before isolation. Remove a failed or rejected record only after a successful targeted replay.
