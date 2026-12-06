# T057 acceptance — job findings and an overview across servers

Date: 2026-12-06. Feature: F26 / S13. Ticket: T057.
Revision: 5b6e10f (with this change on top)
Result: pending owner review

Branch `feature/t057-findings-overview`, from `feature/t056-results-per-workload`; nothing pushed. Checked on a release build (`target/release/atlas-native.exe`, 0.1.18) against the disposable Linux fixture only.

## What changed

- **Plugin API v3.** `PLUGIN_API_VERSION` is 3; InfraWerf accepts 1, 2 and 3. v3 is the version S13 builds, so T082, T083, T054 and T055 add to it before it ships.
- **Findings.** A v3 job's result may carry `findings`, each `{"reason": "..."}`. They are read only when the run is done (exit code 0), so they never fail a run or pause its schedule. Limits: 20 findings, 160 characters each, control characters removed. In a v1 or v2 plugin, `findings` is ordinary data, as before. Documented in `docs/plugin-api/logic.md#findings`.
- **Where the owner sees them.**
  - The job's last run in the Plugin data tab: "⚑ 2 need attention" and the reasons.
  - The server's card: "⚑ Check backups: 2 need attention".
  - **Findings**, a new main-menu item under Operations: every allowed job's latest finished run on every server, findings first, each with an Open button to that server's Plugin data tab.
- **Only where allowed.** The overview and the card marks are built from the jobs the owner's settings admit on each server at that moment (`plugin_jobs` per server). Withdrawing a plugin on a server removes that server's entries at once, whatever its earlier runs found. Runs stay in memory only, as before.
- **The reference plugin** (`examples/systemd-backups`) declares API v3 and reports each failing backup as a finding. `scripts/build_example_job.py` now strips a linked `~/.cargo` path as the plugin repository's build does.

## Criteria

- **The reference plugin's failed backups mark the server's card and its job, without pausing the schedule.**
  - Native suite `plugin-backups`: the job's run was `done` with findings `fixture-backup.service: exit-code` and `fixture-loop-backup.service: exit-code, 12 restarts`. The job card showed "2 need attention" with both reasons; the server card showed "⚑ Check backups: 2 need attention".
  - A 5-minute schedule then ran it unattended: done, same two findings, schedule not paused, 0 failures.
- **One place lists failed backups across every allowed server.**
  - With the plugin allowed on two servers and the job run on both, `job_findings` and the Findings view listed both servers with their two failing backups.
  - After the plugin was withdrawn on the second server, the view, `job_findings` and the map's marks showed only the first. Open went to that server's Plugin data tab.
  - **Owner review of the overview: pending.**

## Checks

| Check | Result |
| --- | --- |
| `mise run check` | pass |
| `cargo test -p atlas-core` | pass, including `findings_are_read_only_from_a_v3_result_and_bounded` |
| UI tests `plugin-jobs-model`, `pack-map-model` | pass |
| `build_example_job.py --check` | pass: `job.wasm` matches its source |
| Native suites `plugin-backups`, `plugin-jobs`, `packs`, `pack-map`, `plugin-views`, `desktop` | pass |

## Notes

- The server card's mark is cut off on a normal-width card ("⚑ Check backups: 2 need attent…"); the full reasons are in its tooltip. For the owner's review.
- The desktop suite now expects Findings in the Operations menu, and the registry test lists it.
