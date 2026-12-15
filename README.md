# The Shop

A local produce market built with **Laravel Rust 0.3.0**. One application serves shopping, catalogue management, picking and a customer API. Place an order, pick an actual pack and ask the customer to approve a price difference on another device. Sales and Fulfillment own their rules and transactions.

Start in the [knowledge base](kb/index.md) to see who owns each part of an order. Use the [review guide](docs/kb-review.md) for a guided reading or the [portable kit](kit/README.md) to reuse the writing and review conventions.

To explore [domain-driven functional modeling](docs/architecture.md#domain-driven-functional-modeling), follow a [customer’s answer](kb/workflows/wf-005-answer-weight-proposal.md) from a command to an integration event and a picker update. Run `make impact ID=WF-005` to locate the code and its tests.

## Start locally

Start with an empty development database. The [relational schema](docs/architecture.md#relational-persistence) replaces the earlier document store. See [reset and retention](docs/operations.md#migrations-and-retention) before reusing a checkout with existing volumes.

For the upstream OKF check also install uv and sha256sum. Use Linux with Docker Engine, Docker Compose, Rust stable 1.99 or later with Clippy and rustfmt, Node.js 22 or later, npm, Python 3.11+, OpenSSL, curl, Bash, Make and PostgreSQL client tools. Rust dependencies need a C toolchain, pkg-config and OpenSSL development headers. The first build downloads dependencies and container images. Playwright downloads a headless Chromium build for browser tests.

```sh
make up
make accounts
```

Open [The Shop](https://localhost:19443/). The TLS certificate is generated for this machine. A browser may prompt for the local certificate on both the store and [the identity origin](https://127.0.0.1:19444/realms/shop). Verify the fingerprint with `openssl x509 -in .local/tls.pem -noout -fingerprint -sha256`. The setup leaves system trust settings untouched.

Use separate browser profiles or isolated contexts for concurrent identities. All seeded accounts use the local demonstration password shown by `make accounts`. Never share the generated environment file.

| Login | Workspace |
| --- | --- |
| olive, sage | Customers with independent orders |
| mira | Merchandiser |
| finn, robin | Pickers |
| alex | All three roles using the workspace switcher |

## Try a weight decision

1. As Olive, order one Hass avocado and 750 g of black grapes. Leave advance consent off. The estimate is $5.38.
2. As Finn, claim the order. Record the avocado and enter 810 g of grapes. Keep both windows visible.
3. As Olive, approve the extra $0.27 within ten minutes. As Finn, pack the approved weight and finish. The receipt should show $5.65.
4. Repeat with 5% flexibility. A 787 g pack is within the bound and 788 g still requires approval. Try changing the catalogue price while a basket is open.

## Commands

| Command | Effect |
| --- | --- |
| `make check` | Format checks, Clippy, unit tests, knowledge and contract validation, drift tests and toolkit extraction |
| `make okf-check`, `make okf-upstream`, `make kb-status` | Validate the local profile and reference format and list editorial state |
| `make trace`, `make impact ID=FR-008` | Build the trace index and follow a requirement to decisions, symbols and evidence |
| `make handoff` | Check a pure change offline using the cached Rust dependencies |
| `make attest`, `make verify-receipt` | Produce a working-file receipt and independently repeat its calculations |
| `make review-packet` | Bind a local design review packet to the current deterministic evidence |
| `make test-boundaries`, `make test-lifetimes` | Verify login rotation, cross-session denial, idle and absolute expiry, and revocation |
| `make test-interaction` | Exercise keyboard creation, narrow layouts, zoom and withdrawal |
| `make status` | Container health, outstanding deliveries, overdue decisions and subscriber lag |
| `make baseline`, `make pilot` | Restart the local application with the weight workflow disabled or enabled |
| `make smoke` | Sign in, open all three workspaces, verify API reads and sign out without creating orders |
| `make test-e2e` | Exercise five real logins, UI and API, consent, access denial and six accessibility scans |
| `make test-evolution` | Exercise conflicting edits, update latency and optional advance consent |
| `make test-races`, `make test-access` | Interrupt workers, test replay, clock precedence and identity loss |
| `make test-inline` | Revalidate authority directly with the queue stopped and check logout after restart |
| `make test-reconnect` | Restart Reverb four times and verify automatic recovery in five open browser sessions |
| `make test-storage` | Compare the installed schema, race retries, check order locks and rollback, then reload withdrawals and corrections |
| `make test-api` | Test the public PKCE client, refresh revocation and actual token expiration |
| `make verify-live` | Run both modes and the complete live suite, ending with the baseline |
| `make stop`, `make down` | Stop host processes or stop the entire stack while preserving data |
| `make reset` | Delete this Compose project's volumes and rebuild the seeded demonstration |

Live tests create example orders, change offer prices and deliberately stop processes. Use an isolated local stack. See the [runbook](docs/operations.md) for clean execution, ports and recovery.

## Find your way

- [Outcome checklist](docs/outcomes.md) and [human acceptance](docs/acceptance.md)
- [Knowledge bundle](kb/index.md) and [agent guide](AGENTS.md)
- [Runtime and delivery](docs/architecture.md), [identity and realtime](docs/identity.md) and [API contract](contracts/openapi.json)
- [Evidence and evolution](docs/engineering.md), [adoption assessment](docs/adoption.md) and [UI and assets](docs/interface.md)

The design targets an inspectable local example. Review [known limitations](docs/adoption.md) before considering deployment.
