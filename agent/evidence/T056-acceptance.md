# T056 acceptance — a result per workload

Date: 2026-12-06. Feature: F26 / S13. Ticket: T056.
Revision: 84e2edb (with this change on top)
Result: pass

Branch `feature/t056-results-per-workload`, from `docs/activate-s13`; nothing pushed. Checked on a release build (`target/release/atlas-native.exe`, 0.1.18) against the disposable Linux fixture only.

## What changed

- InfraWerf keeps the latest result of a pack command for each set of parameters it ran with, newest first, at most 32 per command and server (`atlas_core::pack::RESULTS_PER_COMMAND`, `remember`). They stay in memory only and are dropped whenever what plugins may do changes, as before.
- `PackCommandView` gains `results`. `observation` stays, as the newest of them, so badges, views and older callers behave as before.
- A job's `run_command` and a view's action now answer that run's own observation, not whatever ran last for the same command.
- The Plugin data tab lists every kept result, with "The latest result for each service it ran for, newest first." The view API's `GET observations` adds `results` (documented in `docs/plugin-api/views.md`; additive, same API version).

## Criteria

- **After the reference plugin's job runs, the Plugin data tab shows each backup's last result.**
  - Native suite `plugin-backups`: after "Check backups" ran, the Last result card listed `fixture-nightly-backup.service: Healthy: success`, `fixture-loop-backup.service: Unhealthy: exit-code` and `fixture-backup.service: Unhealthy: exit-code`, newest first. `pack_state` returned the same three, with `observation` equal to the first.
  - Two runs by hand, for two backups, also kept both.
- **The bound and the in-memory rule hold.**
  - Core test `one_result_is_kept_per_workload_newest_first_within_the_bound`: a rerun replaces its own result, 37 workloads leave 32, and a command without parameters keeps one.
  - Native suite `packs`: turning all plugins off still forgets earlier observations. Nothing is written to disk; the store is unchanged.

## Checks

| Check | Result |
| --- | --- |
| `mise run check` (contracts, schema, TypeScript, format, cargo check) | pass |
| `cargo test -p atlas-core` | pass (96 unit tests and all integration tests) |
| `node --test ui/pack-map-model.test.ts` | pass |
| Native suites `plugin-backups`, `packs`, `pack-map`, `plugin-views`, `plugin-jobs` | pass |

The `packs` and `plugin-backups` suites expected one result on a card after a second run; both now expect the list.

## Notes

- The reference plugin's README no longer lists "one backup at a time" as a limit. Its job still writes one log line per backup; removing that is left to the plugin.
