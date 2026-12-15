# Local operation and recovery

## Services

The application runs on the host. Compose starts four third-party services under a dedicated project. Linux host networking lets Keycloak reach the loopback back-channel callback. All published ports bind to loopback.

| Service | Pinned release | Port | Purpose |
| --- | --- | --- | --- |
| [PostgreSQL](https://hub.docker.com/_/postgres) | 19.0 Alpine | 19432 | Two isolated schemas, framework database and separate Keycloak database |
| [Redis](https://github.com/redis/redis/releases/tag/8.12.2) | 8.12.2 Alpine | 19479 | Session state, access metadata, scheduler locks and queue |
| [NATS](https://github.com/nats-io/nats-server/releases/tag/v2.15.3) | 2.15.3 Alpine | 19422 | File-backed JetStream |
| [Keycloak](https://github.com/keycloak/keycloak/releases/tag/26.8.2) | 26.8.2 | 19490 | OIDC authority behind the identity TLS origin |
| Laravel HTTP and Reverb | Rust framework 0.3.0 | 19401 and 19402 | Private application and Pusher protocol listeners |
| TLS ingress | Node with ws | 19443 and 19444 | HTTPS and WSS for the shop, HTTPS for identity |

Versions were selected from stable releases on 2026-12-14. Keep exact tags until upgrades have passed both live modes. The PostgreSQL 19 volume mounts at `/var/lib/postgresql`. Never attach a data directory from an earlier major release without a supported migration. Initialization creates roles and grants on the first database start. The realm import likewise applies to a new realm.

## Lifecycle

`make configure` generates secrets, a local certificate and a realm import. Keep the environment and volumes together. The setup writes secrets under an owner-only directory so Docker can mount a readable realm file inside the container. Check the browser certificate fingerprint before accepting it. The project never installs a trusted root.

The launcher drops provisioning, database administrator and test credentials before starting child processes. The TLS proxy receives no database, broker, Redis or OIDC credentials. The queue can finish a pending Sales observation after a mode change and has no Fulfillment connection. The scheduler needs both context connections for delivery inspection. The shared local operating system account can read the environment file. These export rules reduce accidental exposure within the demonstration. They provide no isolation from another program running as the same user.

`make up` builds the frontend and Rust application, verifies issuer discovery, applies idempotent migrations, seeds new state, and starts the processes. Keycloak's first bootstrap can take several minutes. The launcher copies the built executable to `target/runtime/app` while the processes are stopped. Child commands and the scheduler use this pinned path across subsequent Cargo builds. Restart with `make up` to adopt a new build. A scheduled pass starts immediately. The long-running scheduler covers subsequent minutes. `make stop` leaves containers running. `make down` preserves volumes. `make reset` removes the project's volumes and starts with empty orders, a new realm and sample offers. Use reset only when local data is disposable.

Use `infra/run list` for Laravel commands. Log files under `target/` include web, edge, worker, scheduler, initial, queue, prepare and reverb. The launcher stores PID files in `.local/`. Restart using `make up` after a build. Use `make pilot` to enable the observer or `RECONCILE=inline make up` to exercise direct identity checks. A second worker can be launched with `infra/control replica`. Stop just that worker with `infra/control stop-one replica`.

## Fault diagnosis

| Symptom | Inspect | Recovery |
| --- | --- | --- |
| Accepted order missing in picking | `infra/run delivery:inspect`, database and broker health, worker log | Start the relay. Wait for expired five-second leases and unacknowledged deliveries. Confirm a single preparation. |
| Failure after repeated delivery | Consumer, event and correlation IDs in worker log, failures table | Correct the cause. Run `infra/run delivery:retry CONSUMER EVENT_UUID`. Check retry audit and subscriber lag. |
| Expired proposal still pending | `infra/run schedule:list` and oldest overdue age | Run `infra/run sales:expire-proposals` to drain overdue decisions. The same operation is safe to repeat. |
| Stale session or disconnected socket | Check issuer, queue, access freshness, subscriber lag, ingress and Reverb | Run `RECONCILE=inline infra/run sessions:reconcile` for immediate issuer checks. Reauthenticate after revocation. Never extend deadlines to work around queue lag. |
| Workflow missing a wake-up | `infra/run workflow:list`, `infra/run workflow:show RUN_ID`, queue log | Run `infra/run workflow:recover`. Prune completed technical runs after the retention period. Preserve business history. |

## Test isolation

A verification run needs exclusive use of these ports. Stop any current local instance with `make down`. Run `COMPOSE_PROJECT_NAME=shop-four-validation make verify-live` in a clean environment and then `COMPOSE_PROJECT_NAME=shop-four-validation make down`. Restart the demonstration with `make up`. The tests use only the seeded local realm and assume the original basket and product fixtures. Keep the validation project separate from a populated store. During recovery tests a fixture-specific SQL adjustment moves a stored deadline into the past. Fault controls stop worker processes immediately after publication or after applying a delivery. Keep those environment switches unset during ordinary use.

## Reading a failure

1. Run `infra/run delivery:inspect`. The first two rows describe the context outboxes. Check `pending`, `oldest_seconds`, `abandoned`, `failures` and `rejected`. Next look at `oldest_overdue_ms` and JetStream's pending, unacknowledged and redelivered counts per subscription. The optional observer can retain a durable position when disabled.
2. Follow the committed operation's correlation ID in the JSON lines in `target/web.log` and `target/worker.log`. Subscriber attempts identify the subscription and event. Do not paste session cookies, tokens, raw payloads or realm imports into a report. Framework diagnostics can appear alongside structured records.
3. A pending Sales row with a pending Fulfillment delivery can mean the broker accepted the publication before the relay recorded it. An unacknowledged delivery can already have a committed effect. Restart the worker, wait out the lease and acknowledgment windows and check the cause ID on the single resulting assignment. Avoid manual inserts or changing the event ID.
4. For unreadable bytes, keep the original subject and sequence. After deploying a compatible decoder, use `infra/run delivery:retry CONSUMER sequence-N` with the actual decimal stream sequence in place of N. A failed decode must leave the row intact. A successful retry records its audit entry and removes the isolated row. Only replay an observer with the pilot enabled.
5. For an overdue proposal, check that the scheduler is running and invoke `infra/run sales:expire-proposals`. It drains batches of 64 and prints the checked count. Compare Sales history with the matching Fulfillment line. For a stale page, distinguish delayed business delivery from a missing live hint. Re-read the protected page over HTTP. If only Reverb is down, use `infra/control start-one reverb` and confirm a fresh, authorized snapshot after resubscription.
6. Use `RECONCILE=inline infra/run sessions:reconcile` for a direct issuer check during a queue outage. The default command schedules eligible checks on Redis. A stale or revoked login cannot authorize requests. A fresh sign-in may be required.

The [recovery suite](../tests/recovery.mjs) checks the actual diagnostic output while the relay, consumer and scheduler are stopped. It verifies redelivery attempts and the unique resulting effect. The [reconnection suite](../tests/reconnect.mjs) checks the Live indicator and current server time under the original login. Crash hooks are restricted to debug builds. The tests also simulate a missed workflow wake and expired worker lease by changing only their own technical records.

## Migrations and retention

Use an empty database for this development schema. On a new checkout, `make up` provisions the stack. If local volumes contain the previous document schema, keep them separate or run `make reset` **only when all local demo data can be discarded**. This stops the processes, deletes the project's Compose volumes and starts a clean stack, including the identity provider and broker. There is no upgrade or dual-read path.

`infra/run shop:prepare` applies each adapter's idempotent SQL and seeds missing catalogue entries. Framework queue and workflow tables use the framework schema builders. A technical table stores a unique key for each observed opening. Run preparation before processing deliveries. Each business adapter owns its tables and queries.

On a disposable stack, `make test-storage` compares each role's installed schema with [the contract](../contracts/storage.json), checks the envelope identities and expiry index, races two retries, exercises row locking across orders and forces a transaction rollback. It also reloads a withdrawal that arrived before its measurement and a correction with a previous pack. The tests create sample business data.

When enabled, the observer schedules recovery every minute and daily pruning of completed workflow history using the framework's default 24-hour window. Its opening keys survive pruning. Retain those keys for as long as original events may be replayed. The example keeps commercial records, inboxes, retry history and opening keys until a disposable reset. Plan archiving, data retention and restore procedures before using this design for a long-lived store.
