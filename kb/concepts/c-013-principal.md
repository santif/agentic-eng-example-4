---
type: Domain Concept
title: "Principal"
description: "An account whose permissions determine what a person can see and do."
tags: [shared, concepts]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T10:59:28Z" }
x-spec-id: "C-013"
x-spec-owner: "Shared"
---
# C-013 · Principal

The store recognizes an account by its identity provider and the account's permanent identifier there. A person can be a customer, a merchandiser and a picker. Choosing a workspace changes the view. The person's roles, ownership of the order and current assignment determine which actions are allowed.

Two people with the same display name still have separate baskets and orders.

## Related concepts

- [ADR-003 · Delegated identity](../decisions/adr-003-delegated-identity.md)
- [BR-006 · Visibility](../rules/br-006-visibility.md)
- [CTX-001 · Sales](../contexts/ctx-001-sales.md)
- [CTX-002 · Fulfillment](../contexts/ctx-002-fulfillment.md)
- [UC-012 · Open or end a workspace](../operations/uc-012-open-or-end-a-workspace.md)
- [BR-010 · Login and credential lifetime](../rules/br-010-login-and-credential-lifetime.md)
