# Requirements

**What must a person be able to accomplish?** Identify the actor, the goal and the observable result. Give acceptance conditions a reader can check, including what the person sees when an important condition fails.

- [FR-001 · Manage catalogue](fr-001-manage-catalogue.md) - A merchandiser can create products, update their terms and control what shoppers can buy.
- [FR-002 · Place a pickup order](fr-002-place-a-pickup-order.md) - A customer can build a basket, review current prices and place a single pickup order.
- [FR-003 · Assign preparation](fr-003-assign-preparation.md) - Only one assigned picker at a time can view and update an order’s preparation.
- [FR-004 · Supply actual quantities](fr-004-supply-actual-quantities.md) - An assigned picker can record a suitable pack, request approval for extra weight or record an explained omission.
- [FR-005 · Decide an excess](fr-005-decide-an-excess.md) - Only the customer who placed the order can decide within ten minutes whether to pay for an exact heavier pack.
- [FR-006 · Confirm pickup outcome](fr-006-confirm-pickup-outcome.md) - Sales verifies the completed preparation against agreed terms and confirms one final pickup result and amount.
- [FR-007 · Protect customer and staff access](fr-007-protect-customer-and-staff-access.md) - Every signed-in customer, merchandiser or picker can view and change only what their current roles and active session allow.
- [FR-008 · Authorize limited excess](fr-008-authorize-limited-excess.md) - A customer can opt in at checkout to allow up to five percent extra weight on each weighed item for that order only.
- [FR-009 · Recover live views](fr-009-recover-live-views.md) - Signed-in workspaces update automatically without discarding active drafts or stranding users after a disconnect.
- [FR-010 · Replay safely](fr-010-replay-safely.md) - Retrying an interrupted command or redelivering a message produces at most one business effect.
- [FR-011 · Use the customer API](fr-011-use-the-customer-api.md) - An external customer application can read and update its own shopping state under the same commercial rules as the web market.
- [FR-012 · Recover overdue decisions](fr-012-recover-overdue-decisions.md) - An operator can inspect delivery health, drain overdue decisions and replay quarantined messages without changing commercial rules.
