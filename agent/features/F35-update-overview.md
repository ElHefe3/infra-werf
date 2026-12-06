# F35 — Updates across every server

<!-- atlas-feature: {"id":"F35","scope":"S21","depends_on":["F33","F26"],"deferred":false} -->

## Work packet

**Outcome:** One place shows pending, security and reboot counts for every server where the Updates plugin is allowed, and the map marks servers that need attention.

**User journey:** Open the Updates overview → see every allowed server with its counts and when they were read → follow a marked server on the map to its Updates tab.

**Scope:** [S21](../scopes/S21-update-overview.md). **Feature prerequisites:** [F33](F33-update-cve-report.md), [F26](F26-plugin-api-gaps.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation. Feature completion is derived from its tickets and scope gate, not independently marked done.

Context: split from F33 on 2026-12-05 when the owner activated S19, because it needs job findings and an overview across servers from S13 (T056, T057), activated the same day.

## T078 — Security updates across every server

<!-- atlas-ticket: {"id":"T078","feature":"F35","status":"todo","depends_on":["T077","T056","T057"],"evidence":null} -->

**Pillars:** P1, P4

### Outcome and included work

The Updates plugin uses the job findings and the overview across servers from [T057](F26-plugin-api-gaps.md):

- a server with security updates or a pending reboot is marked on the map and in the job list, without pausing the schedule;
- one overview lists every allowed server with its pending, security and reboot counts, and shows when each count was read.

### Exclusions

Anything that applies updates (F34).

### Implementation and contracts

Uses T056 (a result per workload) and T057 (findings and an overview). Those tickets are built in S13; this ticket starts once they are done. The overview shows only servers where the owner allowed the plugin. A count older than the schedule is shown as stale, not as current (P1).

**Ticket dependencies:** [T077](F33-update-cve-report.md), [T056](F26-plugin-api-gaps.md), [T057](F26-plugin-api-gaps.md).

### Acceptance criteria

- [ ] A server with security updates is marked on the map and in its job, and the schedule keeps running.
- [ ] The overview lists every allowed server and no other, and marks stale counts.

### Verification

Core and native tests; owner review of the overview.

### Evidence and closure

Draft: [T078 acceptance](../evidence/T078-acceptance.md). Built 2026-12-06; waits for T057 and the owner's review.

### Stop conditions

Stop if the overview would show a server where the plugin is not allowed.
