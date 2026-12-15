# Quality

**How good must the result be?** State the target, units, conditions and measurement procedure. Distinguish the target from observed results so a reader can repeat the measurement and judge the outcome.

- [QA-001 · Live convergence](qa-001-live-convergence.md) - With five active sessions, target 1 second at the 95th percentile for price updates and 3 seconds for reconnects.
- [QA-002 · Authority freshness](qa-002-authority-freshness.md) - Deny known revocations on the next protected request and close the affected live socket within one second locally.
- [QA-003 · Recovery and isolation](qa-003-recovery-and-isolation.md) - Retries and recovery must leave one business effect for each accepted action and preserve isolation between areas.
- [QA-004 · Accessible interaction](qa-004-accessible-interaction.md) - Target WCAG 2.2 AA for the shopping and staff journeys, including recovery from errors.
