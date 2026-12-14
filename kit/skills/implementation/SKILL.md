---
name: implementation
description: "Implement contract-driven functional changes and their adapters."
---

# Implementation

Read only the affected slice and neighboring invariants. Add a failing executable example. Keep state and time explicit, perform I/O in adapters and bind each integration effect to its transaction. Add wire and persistence examples, rejection cases and interruption tests. Run structural, contract, unit and live checks. Present the evidence with remaining concerns.

Use the host impact query in reverse to find readers and regressions. Capture the first failing example. Test alternate orderings and retries against the same state. Verify migration on previously written records and fresh setup. Check every newly visible action under the wrong role. Re-run the affected journey and document any infrastructure you could not exercise.
