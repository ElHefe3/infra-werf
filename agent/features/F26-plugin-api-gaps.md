# F26 — Deferred plugin API gaps found by the reference plugin

<!-- atlas-feature: {"id":"F26","scope":"S13","depends_on":["F25"],"deferred":false} -->

## Work packet

**Outcome:** The plugin API can express what the reference plugin (T051) needed and had to do without.

**User journey:** A plugin author writes the backup overview they actually wanted: every backup on every server, with its next run and its user-scope workers, in one place.

**Scope:** [S13](../scopes/S13-plugin-api-next.md). **Feature prerequisites:** [F25](F25-open-source-readiness.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation. Feature completion is derived from its tickets and scope gate, not independently marked done.

Found while building `examples/systemd-backups`; see [T051 acceptance](../evidence/T051-acceptance.md). T082 and T083 were found while building the Updates plugin ([T077](F33-update-cve-report.md)).

The owner activated S13 on 2026-12-05, first of all to unblock the updates overview across servers ([S21](../scopes/S21-update-overview.md)). T056, T058, T082, T083 and T055 are done. T057 waits for the owner's review of the overview ([draft evidence](../evidence/T057-acceptance.md)); T054 waits for the owner's decision in [D078](../discovery/D078-pack-argument-patterns.md).

## T054 — Patterns in pack arguments

<!-- atlas-ticket: {"id":"T054","feature":"F26","status":"in_progress","depends_on":["T051"],"evidence":null} -->

### Outcome and included work

A pack argument may hold `*`, `?` and `[...]`, which programs such as `systemctl` and `journalctl` match themselves. Today `systemctl list-units 'lab-*-backup.service'` is refused as an unsafe argument, so the reference plugin lists every failing service instead of its backups.

### Exclusions

Anything that would let a shell or the program rule be bypassed.

### Implementation and contracts

No shell reads pack arguments, so these characters reach the program as text. Check that no program in common use expands them into something the owner did not read, add them to the safe set, and show them plainly on the plugin's page. A new plugin API version.

**Ticket dependencies:** [T051](F25-open-source-readiness.md).

### Acceptance criteria

- [x] A pack can list `lab-*-backup.service` units; the reference plugin's failing list shows only backups.
- [x] Manifest tests cover the new characters; older API versions still refuse them.

### Verification

Manifest tests; the reference plugin's native suite.

### Evidence and closure

Draft: [T054 acceptance](../evidence/T054-acceptance.md). Built and passing on a release build, 2026-12-06; waits for the owner's decision in [D078](../discovery/D078-pack-argument-patterns.md).

### Stop conditions

Stop if any program in the allowed set would treat a pattern as more than a match.

## T055 — Composed and user-scope parameters

<!-- atlas-ticket: {"id":"T055","feature":"F26","status":"done","depends_on":["T051"],"evidence":"../evidence/T055-acceptance.md"} -->

### Outcome and included work

Two parameter gaps:

- A parameter fills only a whole argument, so a pack cannot read the timer of a chosen service (`lab-a-backup.timer` from `lab-a-backup.service`) and cannot show a backup's next run.
- Parameters offer only system-scope services and containers. A backup worker running as a user service, as one on the owner's lab does, cannot be chosen.

### Exclusions

Free text from the owner or the plugin as a parameter value.

### Implementation and contracts

Allow a parameter inside an argument with fixed text around it (`--unit={unit}`), and a derived form of a unit name (its stem). Add `user_service` as a parameter source. The value still comes only from discovery, and must stay a safe argument after composition. A new plugin API version.

**Ticket dependencies:** [T051](F25-open-source-readiness.md).

### Acceptance criteria

- [x] The reference plugin shows each backup's next run.
- [x] A user-scope service can be chosen and is checked against what the session discovered.

### Verification

Manifest and pack tests; native suite.

### Evidence and closure

[T055 acceptance](../evidence/T055-acceptance.md): pass on a release build, 2026-12-06.

### Stop conditions

Stop if composition could produce an argument the owner did not see.

## T056 — A result per workload

<!-- atlas-ticket: {"id":"T056","feature":"F26","status":"done","depends_on":["T051"],"evidence":"../evidence/T056-acceptance.md"} -->

### Outcome and included work

InfraWerf keeps only the latest result of each command, whatever workload it ran for. Running "Last result" for three backups leaves one, so the Plugin data tab cannot show all backups at once, and the reference plugin's job has to report them in its log instead.

### Exclusions

Saving results to disk (pack results stay in memory).

### Implementation and contracts

Keep the latest result per command and parameter value, within a bound, and show them as a list. A change to the interface and to what a job's `run_command` answers, within the current API version if additive.

**Ticket dependencies:** [T051](F25-open-source-readiness.md).

### Acceptance criteria

- [x] After the reference plugin's job runs, the Plugin data tab shows each backup's last result.
- [x] The bound and the in-memory rule hold.

### Verification

Pack tests; native suite.

### Evidence and closure

[T056 acceptance](../evidence/T056-acceptance.md): pass on a release build, 2026-12-06.

### Stop conditions

None beyond the scope's.

## T057 — Job findings and an overview across servers

<!-- atlas-ticket: {"id":"T057","feature":"F26","status":"in_progress","depends_on":["T051","T056"],"evidence":null} -->

### Outcome and included work

Two gaps:

- A job can only succeed or fail. A backup check that works and finds two failed backups shows "Finished", and the server's card says nothing. A failing exit code would be wrong too: three in a row pause the schedule.
- Every plugin point is per server. "Which backups failed, anywhere?" needs one place across servers, and the ticket's own working assumption was an overview across servers.

### Exclusions

A plugin-drawn page outside the isolated view model.

### Implementation and contracts

Let a job's result carry findings (attention, with a short reason) that a badge can show and the job list can mark, separate from success or failure. Add an overview across the servers where the owner allowed the plugin, as a view or a built-in list of findings. A new plugin API version.

**Ticket dependencies:** [T051](F25-open-source-readiness.md), [T056](F26-plugin-api-gaps.md).

### Acceptance criteria

- [x] The reference plugin's failed backups mark the server's card and its job, without pausing the schedule.
- [ ] One place lists failed backups across every allowed server.

### Verification

Core and native tests; owner review of the overview.

### Evidence and closure

Draft: [T057 acceptance](../evidence/T057-acceptance.md). Native suites pass on a release build, 2026-12-06; owner review of the overview pending.

### Stop conditions

Stop if an overview would show a server's data where the plugin is not allowed.

## T058 — Clear errors for a module's command

<!-- atlas-ticket: {"id":"T058","feature":"F26","status":"done","depends_on":["T051"],"evidence":"../evidence/T058-acceptance.md"} -->

### Outcome and included work

When a job's `run_command` fails, the module always hears `not_granted`, whether the plugin lacks permission, the parameter is not a discovered workload (while building the reference plugin, a name was passed where an ID is expected), or the command does not exist. The module, and its author, cannot tell which.

### Exclusions

Telling a module anything about the server it is not allowed to read.

### Implementation and contracts

Answer `not_granted`, `unknown_workload`, `unknown_command` and `failed` separately. Documented in [plugin logic](../../docs/plugin-api/logic.md). Additive, within sandbox contract 1.

**Ticket dependencies:** [T051](F25-open-source-readiness.md).

### Acceptance criteria

- [x] Each case answers its own code; a sandbox test shows all four.

### Verification

Core tests.

### Evidence and closure

[T058 acceptance](../evidence/T058-acceptance.md): pass on a release build, 2026-12-06; `not_granted` is reached only by a mid-run withdrawal and is shown by its code path.

### Stop conditions

None beyond the scope's.

## T082 — Exit codes that mean success

<!-- atlas-ticket: {"id":"T082","feature":"F26","status":"done","depends_on":["T051"],"evidence":"../evidence/T082-acceptance.md"} -->

**Pillars:** P1, P3

### Outcome and included work

Some read-only programs report a normal answer with a non-zero exit code:

- `checkupdates` exits with 2 when nothing is pending.
- `grep -c` exits with 1 when nothing matches.

A collector treats every non-zero exit as a failed command, so "nothing to update" and "could not check" look the same. Found while building the Updates plugin (T077), which has to run a second command to tell them apart.

### Exclusions

Reading stderr; treating a timeout or an output limit as success.

### Implementation and contracts

An optional `ok_exit_codes` on a pack command (0 is always included). The plugin page shows it with the command. A new plugin API version.

**Ticket dependencies:** [T051](F25-open-source-readiness.md).

### Acceptance criteria

- [x] A collector with `ok_exit_codes: [2]` reads `checkupdates`' empty output as no rows, and exit 1 still fails.
- [x] Older API versions refuse the field.

### Verification

Pack and manifest tests; the Updates plugin drops its fallback.

### Evidence and closure

[T082 acceptance](../evidence/T082-acceptance.md): pass on a release build, 2026-12-06. The Updates plugin's change is on branch `api-v3` of `infrawerf-plugins`.

### Stop conditions

None beyond the scope's.

## T083 — A job may suggest its schedule

<!-- atlas-ticket: {"id":"T083","feature":"F26","status":"done","depends_on":["T051"],"evidence":"../evidence/T083-acceptance.md"} -->

**Pillars:** P2

### Outcome and included work

A job may declare the schedule it suggests, such as every 360 minutes for the Updates plugin (T077). The owner then sets the schedule with one click instead of choosing a number, and nothing runs until they do.

### Exclusions

Starting a schedule without the owner.

### Implementation and contracts

An optional `suggested_every_minutes` (5–1440) on a job. The plugin page and the Plugin data tab offer it as the default. A new plugin API version.

**Ticket dependencies:** [T051](F25-open-source-readiness.md).

### Acceptance criteria

- [x] The suggested schedule is offered and is not started until the owner confirms it.

### Verification

Core and native tests.

### Evidence and closure

[T083 acceptance](../evidence/T083-acceptance.md): pass on a release build, 2026-12-06.

### Stop conditions

None beyond the scope's.
