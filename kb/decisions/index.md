# Decisions

**Why was this approach chosen?** Describe the problem, the selected approach and the alternatives actually considered. Explain the consequences and what would justify revisiting the decision. Keep unresolved suggestions separate from decisions.

- [ADR-001 · One public application](adr-001-one-public-application.md) - Three roles share identity and terminology. The customer API must agree with web checkout.
- [ADR-002 · Transactional integration](adr-002-transactional-integration.md) - A successful checkout must survive worker, network and broker failure.
- [ADR-003 · Delegated identity](adr-003-delegated-identity.md) - Customers and staff need one login, optional multiple roles and independent client credentials.
- [ADR-004 · Scheduled expiry and durable waits](adr-004-scheduled-expiry-and-durable-waits.md) - Decisions must expire even after extended outages or a late signal.
- [ADR-005 · Exact units and consent](adr-005-exact-units-and-consent.md) - A pack can differ from the request and produce a half-cent tie.
- [ADR-006 · Context-owned persistence](adr-006-context-owned-persistence.md) - Local recovery needs transactionally consistent decisions, projections and event history.
- [ADR-007 · Session-bound live updates](adr-007-session-bound-live-updates.md) - Revoked clients may keep a socket open. UI data may change after assignment loss.
- [ADR-008 · Server-rendered workspaces](adr-008-server-rendered-workspaces.md) - Shopping, editing and packing need different interaction patterns but share commercial rules.
- [ADR-009 · Independent evidence](adr-009-independent-evidence.md) - An author cannot award human approval to an implementation or a generated specification.
- [ADR-010 · Domain-driven functional modeling](adr-010-domain-driven-functional-modeling.md) - Compose local workflows and keep read and write models separate.
