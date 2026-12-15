# Laravel Rust adoption assessment

## Recommendation

Keep Laravel Rust 0.3.0 for the public application, HTML rendering, guards, sessions, CSRF, broadcasting, Console, schedules and technical jobs. Keep the two business contexts in-process with SQLx adapters and JetStream for asynchronous handoffs. This combination supports one customer API and three web workspaces without an ORM or a second frontend domain model. The [architecture](architecture.md) explains the deployment and [operations](operations.md) lists pinned components.

Leave the proposal observer off by default. It correctly followed Sales but did not remove any required commercial operation, the deadline index, the scheduler or the integration worker. Reconsider a workflow for multiple independent waits, where replay would replace hand-written orchestration.

## Capability register

The cost column describes code and operational responsibilities. Implementation hours were not recorded. The [fresh-agent exercise](engineering.md#what-the-checkout-exercise-exposed) measured elapsed time on one prepared change only.

| Capability | Laravel contribution | What remains to maintain and why | Alternative and evidence |
| --- | --- | --- | --- |
| Routing and responses | One application, web and API groups, middleware, form and JSON responses | Typed dispatch, body limits, safe public results and workspace checks | Split HTTP services add a network boundary to every command. [Journey](../tests/journey.mjs) and [access boundaries](../tests/boundaries.mjs) |
| Identity | Session and request guards, ORM-free user provider and cryptography | OIDC discovery, code exchange, PKCE, issuer keys, logout validation and resource ownership | An online identity check per command adds issuer latency. [PKCE](../tests/pkce.mjs) and [access](../tests/access.mjs) |
| Sessions | Encrypted Redis sessions, cookie handling and login rotation | Per-login handle, revalidation, revocation scope and compare-and-set for delayed results | Cookie-only identity does not meet the socket revocation objective. [Lifetimes](../tests/lifetimes.mjs) and [registry](../app/src/identity.rs) |
| Forgery prevention | Web middleware and session tokens | Include the token on forms, async posts and private channel authorization. Keep bearer clients separate. | Separate stateless clients would own their token security. [Denials](../tests/journey.mjs) |
| Validation | HTTP request boundary, status and error responses | Lossless serde input, quantity bounds, typed refusals, BigDecimal and domain checks | Generic numeric coercion risks changing decimal semantics. [Catalogue](../contracts/refusals.json) and [examples](../tests/decisions/src/main.rs) |
| UI | Server-rendered MiniJinja and public assets | Local CSS, photography, semantic HTML, keyed region reconciliation and focus handling | Full navigation is simpler but discards a competing draft. [Interaction](../tests/interaction.mjs) and [editing](../tests/evolution.mjs) |
| Broadcasting | Echo, local Reverb, Laravel channel authorization and immediate presence broadcasts | WSS ingress, session monitoring, audience filtering, scoped hints and HTTP recovery | Periodic reads alone miss the live interaction objective. [Recovery](../tests/reconnect.mjs) and [identity policy](identity.md) |
| Console | Registered application and framework commands | Inspect lag, replay one quarantined record, run catch-up or reconciliation and prepare the schemas | Standalone administration binaries duplicate boot and configuration. [Diagnostics](operations.md#reading-a-failure) |
| Scheduling | Sub-minute callbacks, overlap protection and singleton maintenance | Indexed expiry batches, startup catch-up, serialized commercial clock and operational checks | An external timer would still need these operations. [Fault suite](../tests/recovery.mjs) |
| Queues | Redis dispatch, bounded retries, backoff, worker isolation and test fakes | Send only due handles, validate again at execution and reject late writes | Inline checks are usable for manual recovery. [Direct mode](../tests/inline.mjs) and [queued mode](../tests/access.mjs) |
| Workflows | Recorded steps, claimed signals, durable waits, recovery, pruning and simulated time | Observe each version once, reconcile an interrupted start, retain keys and read the authoritative outcome | The scheduled baseline suffices. [Observer](../app/src/jobs.rs), [ledger](../services/support/src/observation.rs) and [comparison](../tests/workflow.mjs) |
| Persistence and delivery | Framework-owned technical tables | Two SQLx adapters, transaction ports, command replay, outboxes, inboxes and independent durable subscriptions | An ORM or framework queue alone would still require atomic cross-context delivery. [Storage](../tests/storage.mjs) and [replay](../tests/recovery.mjs) |
| Agent guidance | Six version-matched Laravel skills and dependency-local documentation | Keep knowledge, evidence policy, impact queries and handoff separate from framework upgrades | A framework-only guide lacks domain decisions. [Handoff](engineering.md) and `make extract-check` |
| Testing | Testing application, queue fake, memory workflow store and test clock | Pure examples, independent verifiers, contract mutations, Playwright, axe and real infrastructure | Fakes alone cannot prove durable restart or real revocation. [Evidence policy](../kb/governance/gov-001-authoring-and-evidence.md) |

The two-context architecture motivates JetStream, durable per-consumer positions, SQLx and context grants. Laravel does not require them. Redis also supplies technical work distribution. Keycloak and the socket ingress meet the identity and immediate disconnection goals. The framework's local Reverb process does not replace either of those responsibilities.

## Local evidence

The exercises ran on Linux on 2026-12-14 with the pinned local containers, host processes, a debug build and headless Chromium. The fixture starts with eight offers. The browser exercises use five concurrent authenticated contexts, switch actors and edit an offer twenty times. The outage tests use a second integration replica and two competing schedule launches. Repeat runs add orders to the disposable fixture. Timings are wall-clock samples on this machine. They include local process and browser overhead. They are unsuitable for production capacity estimates.

### Consent, races and recovery

Both modes settled the avocado and 810 g grapes at $5.65, recovered a released preparation at $4.00 and omitted all items after a late approval. The fresh-session exercise separately confirmed 675 g at $3.04 and $5.04 with an avocado, with 674 g refused. With advance consent, 787 g cost $3.54 and 788 g required a new question. A decline omitted that pack.

The database test serialized answers one millisecond before, exactly at and one millisecond after the deadline, plus withdrawal at equality. Only the early approval won. Real workers delivered the resulting decisions. A separate fault test advanced an unanswered fixture's stored deadline during a scheduling outage. It measured until the omission appeared in Fulfillment. The baseline took 369 ms from fixture adjustment and 194 ms from starting the competing runners. With observation enabled it took 996 ms and 655 ms respectively. Each emitted one resolution, even after two concurrent manual catch-ups. Single samples include diagnostic commands and polling. They do not support a speed comparison.

The observer consumed retained baseline events as well as new events. The final comparison matched each of 18 openings to one completed run and exactly one Sales resolution. There were five approvals, ten expiries, two withdrawals and one decline. Delivered duplicates, a late signal before restart and a worker exit after an effect but before recording its step left the same commercial result. The framework's active-run uniqueness originally allowed a completed opening to start again. The durable opening key prevents that replay. The pilot adds about 90 lines for the observer and subscriber dispatch, 59 lines of ledger code, technical tables and operator duties for recovery, pruning and retention.

The relay exercise observed an unpublished leased row after broker confirmation and a changed lease on recovery. The consumer exercise observed pending and unacknowledged counts, a real retry attempt and one assignment event with the original cause. A malformed payload was isolated. A separate targeted replay applied a missing preparation and recorded the retry. The exercise uses actual process exits in debug builds. Database fixtures accelerate business clocks and expired leases where explicitly documented.

### Live propagation and access

A catalogue update starts at the database command timestamp before commit and ends when both shopping pages show the current price. The main sample produced 214 ms at the 95th percentile across 20 changes, with a maximum of 234 ms. The target was 1,000 ms. Reconnection starts immediately before restarting only Reverb and ends when the session has both subscribed again and read a fresh server snapshot under its original login. Four interruptions across five sessions produced 20 samples. The 95th percentile was 818 ms and the maximum 819 ms, against a 3,000 ms target. Neither measurement uses a page reload.

An earlier recovery measurement under concurrent build load reached 4,320 ms p95 and missed that target. It timed the general startup command, including Compose checks, as part of connectivity recovery. The focused test isolates the interrupted Reverb process. The earlier observation remains a warning about whole-stack recovery under load. There is no full-stack three-second guarantee.

| Security observation | Measured locally | Policy and clock |
| --- | --- | --- |
| Application logout | 325 ms in baseline and 347 ms with the pilot | Limit of 1,000 ms from sign-out click to socket closure on another tab |
| Keycloak logout | 361 ms | Limit of 1,000 ms from initiating the provider action to closure. An independent login stayed active. |
| Role removal | 21,338 ms | Limit of 60,000 ms. The test polls the protected resource every 200 ms and restores the role. |
| Queue stopped | First denial observed at 60,087 ms after the login helper returned | Authority expires 60,000 ms after the last successful issuer check. Observation uses a different start and 400 ms polling. This sample cannot resolve the cutoff to the millisecond. |
| Direct reconciliation | 584 ms across the active registry, including process startup | A direct check after 23 seconds kept a new login current at 62,061 ms. Delayed work did not restore it after sign-out. |
| API access | Public authorization code with PKCE, token lifetime 120 seconds | Reject an ID token, wrong audience, non-customer, matching revocation and expired access token. Prevent refresh after logout. |

The failure policy deliberately denies stale web authority. Retry work is bounded to due, still-fresh handles. The application checks the deadline separately from queue throughput. The controlled-time tests check dispatch and retry configuration, a delayed observer with only one minute of the original ten remaining, and wake-up at the original deadline. Real PostgreSQL and JetStream tests independently check the business result.

### Human and technical evidence

An independent browser run reproduced a failed sign-out observation on the navigating tab, a stopped scheduler during development and a stale estimate after approval. It also exposed a competing edit on an unrelated line. Sign-out is now measured on a second tab that remains open. The launcher pins its executable. Dirty forms compare the relevant line, and Sales incorporates a committed answer in the estimate immediately.

An independent repeat on a separate installation passed the purchase and evolution suites, all six journey accessibility scans and a process check across a minute boundary. It measured 216 ms p95 for offer updates and 352 ms for socket closure on application sign-out. A separate two-tab check retained the exact picker field, selection, scroll position and draft when another line changed. A refused quantity restored the same input. The customer's updated estimate appeared 126 ms after the approval timestamp, before the physical pack was recorded. A development build replaced its executable while a separate installation kept serving a signed-in merchant. After a minute boundary the scheduler still ran under the original pinned executable and the same protected login was active at 67,217 ms. These are machine observations. [Human product and accessibility acceptance](acceptance.md) is open.

## Scale of the work

For a sense of ongoing ownership, the application carries about 475 lines of identity code before unit tests, 256 for integration and 142 for the TLS ingress, including comments and blank lines. The change from the initial assessment snapshot touched 24 files under services, five application Rust source files, seven view and browser source files under resources, and all six machine-readable contracts. The knowledge reorganization affected 132 old or new paths, including removed aggregate documents and new indexes. These are directory-level path counts, not a repository diff or labor estimate. The smaller evolution experiment records its own scope and interventions in the [engineering guide](engineering.md#what-the-checkout-exercise-exposed).

## Remaining costs and limits

- Writes lock one business root and the offers needed at checkout. A short per-context publication lock orders outgoing revisions. Measure its contention and paginate customer histories before increasing traffic.
- The web and worker roles each hold both business credentials. Schema grants prevent accidental cross-schema queries through one connection. They do not isolate a compromised process holding both credentials.
- Per-session live authorization costs Redis and HTTP calls. Budget for connections, rate limits and multi-node routing before scaling the local Reverb design.
- Identity reconciliation and scheduled expiry both need the scheduler. If it is absent, unconfirmed sessions lose access within the freshness window and unattended expiry waits for catch-up. A late response cannot extend consent. Use supervised processes and independent liveness alarms for a deployed service.
- The local fixture uses a self-signed certificate, generated demo credentials and test-only grant clients. Retention is deliberately simple. Review issuer configuration, credential rotation, archival and restoration before deployment.
- The receipt identifies local working files. No commit, remote CI result, formal human approval or release is implied.
