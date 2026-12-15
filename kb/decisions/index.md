# Decisions

**Why was this approach chosen?** Describe the problem, the selected approach and the alternatives actually considered. Explain the consequences and what would justify revisiting the decision. Keep unresolved suggestions separate from decisions.

- [ADR-001 · One public application](adr-001-one-public-application.md) - One application serves three workspaces and a customer API through the same business operations.
- [ADR-002 · Transactional integration](adr-002-transactional-integration.md) - Each area persists outgoing messages with the change and recognizes repeated deliveries.
- [ADR-003 · Delegated identity](adr-003-delegated-identity.md) - Keycloak authenticates users. Browser logins and customer API credentials have separate lifetimes.
- [ADR-004 · Scheduled expiry and durable waits](adr-004-scheduled-expiry-and-durable-waits.md) - Sales enforces deadlines at decision time. Scheduled checks and an optional observer find work that is due.
- [ADR-005 · Exact units and consent](adr-005-exact-units-and-consent.md) - Exact decimal comparisons preserve weight limits and each line rounds half up to cents.
- [ADR-006 · Context-owned persistence](adr-006-context-owned-persistence.md) - Each area keeps its own relational state, locks the affected records and saves outgoing facts with each change.
- [ADR-007 · Session-bound live updates](adr-007-session-bound-live-updates.md) - Each login receives private hints and retrieves current data through an authorized read.
- [ADR-008 · Server-rendered workspaces](adr-008-server-rendered-workspaces.md) - The server renders each workspace and browser enhancements preserve active edits during refresh.
- [ADR-009 · Independent evidence](adr-009-independent-evidence.md) - Reproducible checks, observations and explicit human decisions carry different evidence.
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md) - Compose local workflows and keep read and write models separate.
