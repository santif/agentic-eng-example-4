---
type: Query
title: "Inspect delivery"
description: "Operators read outstanding publications, overdue decisions and delivery backlog by consumer."
tags: [shared, queries]
status: draft
generated: { by: "agent:codex", at: "2026-12-15T11:17:30Z" }
x-spec-id: "QRY-007"
x-spec-owner: "Shared"
---
# QRY-007 · Inspect delivery

## Scope and result

An operator can run `infra/run delivery:inspect`. The scheduler also runs it every minute. The command prints separate database rows for Sales and Fulfillment.

| Field | Meaning |
| --- | --- |
| `pending` | Unpublished messages in this outbox |
| `oldest_seconds` | Age of the oldest unpublished message, `null` when there are none |
| `abandoned` | Unpublished messages whose publication lease has expired |
| `failures` | Stored failures for decoded messages |
| `rejected` | Stored messages that could not be decoded or arrived on a mismatched subject |

The Fulfillment store holds failures for the Fulfillment subscriber. The Sales store holds failures for the Sales subscriber, live updates and the optional observer. These are counts. Find individual IDs in the worker log for [targeted recovery](../operations/uc-016-recover-a-delivery.md).

Sales reports `oldest_overdue_ms` from its clock and the earliest pending deadline. Zero means no positive delay, including when there are no pending proposals. The broker reports pending, unacknowledged and redelivered counts for each subscription it can read. A retained observer subscription can accumulate pending messages while the observer is disabled.

## Consistency

The command reads each source separately. A relay can publish between readings. A broker connection or stream error can interrupt the report after the database rows have printed. A zero overdue age says nothing about a failed reply to the picker. Inspection changes no business state.

## Related concepts

- [UC-016 · Recover a delivery](../operations/uc-016-recover-a-delivery.md)
- [UC-013 · Expire a proposal](../operations/uc-013-expire-a-proposal.md)
- [R-010 · Deliver a published fact](../reactions/r-010-deliver-a-published-fact.md)
- [QA-003 · Recovery and isolation](../quality/qa-003-recovery-and-isolation.md)
- [FR-012 · Recover overdue decisions](../requirements/fr-012-recover-overdue-decisions.md)
- [QRY-005 · ListDueProposals](qry-005-listdueproposals.md)
- [ADR-001 · One public application](../decisions/adr-001-one-public-application.md)
