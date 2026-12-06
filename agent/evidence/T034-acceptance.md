# T034 acceptance — desktop monitoring and lifecycle

Date: 2026-12-06. Feature: F16 / S10. Ticket: T034.
Revision: 618fae3
Result: pass

Branch `feature/s13-api-v3`. Release binaries of this branch, against the disposable loopback fixtures only; no real server and not the owner's workspace. The native journey of 2026-11-07 is in [T034 progress](T034-progress.md); this record adds what it left open and the independent review.

## Criteria

- **Persistent, opt-in bounded recurring SSH checks and baseline collection, independent of the selected tab.**
  - Native suite `monitoring` (passed on 2026-12-06 on the release binary of `618fae3`): automatic checks and complete inventory collection run on the topology; outage and recovery are detected periodically under the stable server ID.
- **Prominent reachable/unreachable/unknown/stale status separate from saved inventory; owner-reported offline excludes contact.**
  - The same suite: owner-offline is shown distinctly and never authenticated. The review confirmed every contact goes through one check that refuses owner-offline and non-active servers.
- **Timestamped state transitions and workload changes; bounded history with retention control, no unchanged refresh noise.**
  - The same suite: workload changes are recorded by name and state, an identical refresh adds no event, and **History retention** in Settings changes the limit and back. Pruning is a core test.
- **Configured-source candidates, explicit activation, archive/ignore/restore and permanent local deletion preview.**
  - The same suite: aliases become candidates without contact; archive drains checks, persists through a restart and restores; ignore stops checks; deletion now goes through the native dialog, which previewed "0 relationships and 23 retained history events" before removing them; rediscovery yields a fresh candidate.
- **Safe native-store upgrade with a pre-upgrade backup; restart and failure/recovery proof on controlled data.**
  - Store tests `schema_two_upgrades_after_a_full_recovery_copy_and_survives_a_restart` and `a_failed_schema_upgrade_changes_nothing_and_keeps_its_recovery_copy`: a schema-2 store publishes a complete recovery copy first, upgrades, keeps its servers and relationship, and reopens without a second copy; an upgrade that fails part way rolls back to schema 2 with its copy intact and upgrades once the obstruction is gone. The native suite restarts the app on a real store mid-journey.

## Independent review

[T034 review](T034-review.md), by a separate agent session against `838af86`: the main promises hold. Fixed in `618fae3`:

- **Finding 1 (Medium):** a plugin job's workload action now connects and acts under the contact lock and checks the server again once connected, so an owner-offline, archive or ignore change waits for it or stops it.
- **Finding 2 (Medium):** a server whose SSH identity waits for review refuses every owner-facing contact (Refresh, Files, Terminal, plugins, jobs, tunnels). Only the monitoring check and accepting the reviewed identity connect. Workspace test `an_identity_awaiting_review_refuses_owner_contact_but_not_the_check`; the native host-key step still clears a review when the original key returns.
- **Finding 6 (Low):** the deletion preview now names the plugin permissions, schedules and sudo exceptions that go, and says the plugin activity log keeps its entries (an audit trail, kept on purpose).

Recorded as limits, not fixed here:

- 3: saving any monitoring setting also resets the server's health probe and closes its Files and Terminal sessions.
- 4: all contact runs one at a time; slow hosts delay others and can make healthy servers show "Status stale".
- 5: each failed upgrade attempt writes another recovery copy; they are not counted or shown.
- 7: a server set to "Candidate" by hand goes through candidate-only paths.
- 8, 9 (Info): a deleted configured alias is rediscovered within 60 s; the native "never contacted" proof counts authentications.

## Checks

| Check | Result |
| --- | --- |
| `cargo test -p atlas-core` and `cargo test -p atlas-native` | pass |
| Native suites `monitoring`, `ssh`, `plugin-jobs`, `workload-control`, `workloads`, `files`, `packs`, `plugin-backups`, `apps` | pass on release binaries of this branch, 2026-12-06 |
| Package | `InfraWerf_0.1.19_x64-setup.exe`, SHA-256 `3e0f0ff375e67bedee5606b11b7fb1f950423fd190ed3cc9a99612d49fec6e45`; not installed |

The monitoring suite needed the same first-connection retry as `plugin-install`: WebView2's debugging port can answer before it accepts a connection.
