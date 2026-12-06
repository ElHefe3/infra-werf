# T034 — Independent review of desktop monitoring and lifecycle

Date: 2026-12-06. Reviewer: a separate agent session (not the builder of T034). Reviewed commit `838af86` on `feature/s13-api-v3`. No product code was changed. One throwaway proof is in `.tools/t034-review/lock_proof.py` (ignored folder). The test build used a private target directory, `.tools/t034-review/target/`, which can be deleted.

## Verdict

The paths T034 built hold their main promises. Every SSH contact InfraWerf makes goes through `Workspace::ssh_target`. That function refuses a server that is owner-offline or not `Active`, so candidates, archived, ignored and owner-offline servers are refused for checks, collection, Files, health probes, tunnels and plugin work. The background check takes the global contact mutex and checks the record's revision and host again under it. `set_monitoring`, host edits, removal and identity acceptance all take that mutex, so they wait for the current check to finish and a stale observation cannot be saved (compare-and-set on revision, host and policy). Monitoring never writes OpenSSH trust files: every command uses `StrictHostKeyChecking=yes` and `UpdateHostKeys=no`, and the only `known_hosts` written is a private temporary pin file. The schema 2→3 upgrade publishes a complete, fsynced copy before it changes anything. It does so under an SQLite exclusive lock that survives the intermediate `COMMIT`; I proved this with a throwaway script. A failed upgrade rolls back and can be retried. History is bounded and pruned on every insert. A refresh with nothing new adds no event. Discovery only reads the primary SSH config file and creates each candidate in one transaction.

There are two **Medium** gaps, both just outside the code T034 added. (1) The plugin-job `control` host function contacts a server without the contact mutex and without checking policy again after opening. A change to owner-offline, archived or ignored can therefore be acknowledged while a job connects anyway and runs a workload action. (2) A pending identity review pauses only the automatic check and collection. Manual Refresh, Files, plugin pack observations and job control still connect under the unreviewed key, and Refresh overwrites saved inventory. Fix both before T034 closes, or record them explicitly as limits with the owner's agreement. The other findings are Low or Info. Criterion 5 (native restart and failure/recovery proof) and the native retention UI are still unproven, as T034-progress says. The Rust store tests now cover the upgrade and its failure path.

| # | Severity | Finding |
| --- | --- | --- |
| 1 | **Medium** | Plugin job `control` contacts a server outside the contact mutex with no policy check after opening; an owner-offline, archive or ignore change can be acknowledged and then contacted |
| 2 | **Medium** | A pending identity review pauses only automatic monitoring; manual Refresh, Files, pack observations and job control still connect and collect under the unreviewed key |
| 3 | Low | Saving any monitoring setting also drops the server's service health probe, closes its open Files and Terminal sessions and erases its last-reachable and last-failure times |
| 4 | Low | All contact is serialised on one mutex and one live worker; a few slow hosts delay owner actions and make healthy servers show "Status stale" |
| 5 | Low | Each failed or interrupted upgrade attempt (every launch or Retry) publishes another full recovery copy; copies are unbounded and never shown to the owner |
| 6 | Low | `delete_server_rows` leaves the server's `plugin_activity` rows; the preview does not mention the plugin grants, schedules and elevations it deletes |
| 7 | Low | Any server can be set to "Candidate" in the form, and the candidate-only paths then delete it without a preview or adopt it with checks still enabled |
| 8 | Info | Background discovery re-adds a deleted configured alias within 60 s as a fresh, unpinned candidate |
| 9 | Info | The native journey's "never contacted" proof for the offline alias counts authentications, not connections |

## How it was reviewed

- **Source reading:** `crates/atlas-core/src/monitoring.rs`, `store.rs` (open/upgrade, `delete_server_rows`, `event`), the related parts of `inventory.rs` (`refresh_inventory`, `import_batch`), `ssh.rs` (`configured_aliases`, `literal_aliases`, `verify`, base options), `ssh/conversation.rs` (pin file), `plugin_host.rs` (schema), `src-tauri/src/workspace/monitoring.rs`, `workspace.rs` (`live_contact_guard`, `apply_health`, `configure_health`, `tick_health`, `ssh_target`, `verify_ssh_inner`, `open_files`, `refresh_inventory_guarded`, `invalidate_server`, test `offline_policy_drains_…`), `workspace/jobs.rs`, `workspace/packs.rs` (`run_pack_observation`), the tunnel reaper in `workspace/tunnels.rs` (read only), the monitoring commands and `update_server`/`remove_server` in `lib.rs`, `ui/live-monitoring.tsx`, `ui/live-model.ts`, the removal dialog in `ui/main.tsx`, `scripts/verify_native_monitoring.mjs`.
- **Tests:** `mise run exec -- cargo test -p atlas-core --locked` with `CARGO_TARGET_DIR=.tools/t034-review/target`: 236 passed, 0 failed, 2 ignored (the real-SSH fixture tests), including the monitoring unit tests and the two schema tests in `tests/store.rs`. The `src-tauri` test `offline_policy_drains_contact_then_blocks_manual_and_background_admission` was read, not run.
- **Lock proof:** `.tools/t034-review/lock_proof.py` (SQLite 3.45.3). It opens a connection with `PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE;`, reads, then `COMMIT`s, which is the same sequence as `Store::open`. A second connection is then refused both reads and writes (`database is locked`). So the lock stays held across the gap between `COMMIT` and the upgrade's backup.
- **Not run:** InfraWerf, the native suites and any real server, as the brief required.

## Findings

### 1. Medium — Plugin job `control` contacts a server outside the contact mutex

**What.** `jobs.rs:257-293` (`JobHost::control`) calls `ssh_target` once, then `files.prepare`, `begin`, and `files.open` (which runs ssh), then `control_in`. It never takes `live_contact_guard`, and unlike `open_files` (`workspace.rs:850-886`) and `run_admitted` (`packs.rs:309`/`346`), it does not call `ssh_target` again after the session opens. `Workspace::set_monitoring` (`workspace/monitoring.rs:47-57`) drains only contact that holds the mutex. It then calls `invalidate_server`, which closes the sessions that exist *at that moment* (`files.rs:1422`).

**Scenario.** A scheduled plugin job (`tick_jobs`) reaches `control` on server X and passes `ssh_target`. Before `files.open` registers its session, the owner sets X to owner-offline. `set_monitoring` gets the mutex at once, commits, closes X's sessions (there are none yet) and returns "saved". The job's `files.open` then connects to X and `control_in` runs the action, for example a service restart, on a server the owner has just said must not be contacted. The same window applies to archive, ignore and a host edit. The window is short but real, and it runs a mutating action.

**Recommended fix.** In `control`, hold `self.workspace.live_contact_guard()` from `ssh_target` until the session is open. After `files.open`, check `ssh_target(&self.server)? == target` and close the session if it differs, as `open_files` does. Add a test like `offline_policy_drains_…` for the job path.

### 2. Medium — A pending identity review pauses only automatic monitoring

**What.** The replacement-key pin is held only in the monitoring record (`fingerprint`/`pending_fingerprint`, `monitoring.rs:62-74`) and is checked only by the background check (`workspace/monitoring.rs:170-171`) and `accept_live_identity`. `ssh_target` (`workspace.rs:788-803`) does not look at `pending_fingerprint`. `refresh_inventory` (`workspace.rs:888-894`) passes `source_binding = None`, so the binding comparison at `refresh_inventory_guarded` is skipped. `Store::refresh_inventory` (`inventory.rs:360-444`) does not compare the new binding with the stored one. The pause matters most when the owner has already put the new key in `known_hosts`, because that is when OpenSSH lets the connection through.

**Scenario.** The server's host key is replaced and the new key is in `known_hosts`. The background check sets `pending_fingerprint` and pauses automatic collection, which is correct. Meanwhile the owner clicks Refresh on the server, or a plugin schedule runs a pack observation or a control action. All of them authenticate with the unreviewed key. Refresh rewrites saved inventory and its `source_binding` from the new identity before anyone has reviewed it. The contract says changed identities "require explicit review and fresh trusted verification". The UI says a changed key "requires review before collection".

**Recommended fix.** Make the pin part of the admission check. Either refuse in `ssh_target` (or in a helper that every collecting or acting path calls) while `pending_fingerprint` is set, with a clear "identity review pending" error. Or pass the pinned fingerprint into `refresh_inventory_guarded`, `run_admitted` and job `control`, and compare it with the session's verified key, as the automatic path already does with `source_binding`. At minimum, refuse manual Refresh while a review is pending.

### 3. Low — Saving monitoring settings has side effects beyond the policy

**What.** `Workspace::set_monitoring` always calls `cancel_health(id)` and `invalidate_server(id)` (`workspace/monitoring.rs:53-55`), even when the change only widens permission, for example a new interval or enabling checks. `Store::set_monitoring` resets `reachability` to its default (`monitoring.rs:212`).

**Scenario.** The owner has Files or a Terminal open on a server and a service health probe set up. They change the check interval from 60 to 120 s. Their sessions close, the health probe disappears without notice (it is held only in memory and is not re-created), and "Last reachable" shows "Never" until the next check.

**Recommended fix.** Cancel and invalidate only when the new policy no longer permits contact, or when it permitted contact before and the lifecycle changes. Keep `last_success_at`/`last_failure_at` across a policy save. Only the state needs to return to unknown.

### 4. Low — All contact is serialised; a few slow hosts make everything wait or look stale

**What.** `tick_live` runs one check at a time for the whole application (`workspace/monitoring.rs:120-123`). That check holds the single `live_contact` mutex (`workspace.rs:214`) through verify, session open and inventory collection. Health probes (`workspace.rs:690`), manual verify, Refresh, opening Files, pack observations and every policy, host or remove action take the same mutex. Each step is bounded (`ConnectTimeout=5`, broker deadline `commands.max_duration_secs`, 30 s by default), so nothing hangs forever. But one check with collection against a slow host can hold the mutex for tens of seconds. The mutex is a plain `std::sync::Mutex`, so waiters are not served in order.

**Scenario.** There are 20 monitored servers at the default 60 s interval, and four of them stall until the broker deadline. One round then takes more than 120 s, so `liveStatus` (`live-model.ts:13`, stale after `max(120, 3×interval)` s) marks healthy servers "Status stale". The owner's "Save monitoring" shows "Finishing current check…" for up to the length of one such check.

**Recommended fix.** Use a per-server contact lock (or a read/write lock keyed by server) so that draining one server does not wait for another. Allow a small fixed number of concurrent live checks (for example 4, like `tick_health`). Consider a shorter deadline for the automatic check than for owner-started work. Record the limit in the evidence if it is kept.

### 5. Low — Recovery copies multiply on failure and are never surfaced

**What.** `Store::open` (`store.rs:157-178`) makes a new `pre-monitoring-<random>.sqlite3` on every open of a schema-2 file. If the upgrade fails, or the process dies between `publish` (line 171) and `COMMIT` (line 177), the file stays at schema 2. The next launch, or `Workspace::retry` (`workspace.rs:540`), copies the whole database again. The test `a_failed_schema_upgrade_changes_nothing_and_keeps_its_recovery_copy` asserts two copies after two attempts. Nothing tells the owner where the copy is, and there is no restore path for it (`restore_legacy` is for the Python legacy store).

**Scenario.** An obstruction like the one in the test, or an antivirus lock on the folder, makes the upgrade fail on every launch. Each launch and each Retry adds a full copy of the store to `%APPDATA%\dev.atlas.workspace`. The failure path itself is safe: the store stays at schema 2 and unchanged, so it is recoverable.

**Recommended fix.** Before making a new copy, reuse an existing complete schema-2 copy whose content matches (for example, the same page count and a hash or `data_version` check). Or delete the copy made by a failed attempt, keeping only the one that preceded a successful commit. Report the copy's path once after a successful upgrade, or in the error state.

### 6. Low — Deletion leaves plugin activity rows and the preview is incomplete

**What.** `delete_server_rows` (`store.rs:100-112`) deletes `events`, `edges`, `monitoring` and `plugin_grant` rows, then the server. Through `ON DELETE CASCADE` this also removes `plugin_schedule`, `plugin_elevation` and `edge_kind`. `plugin_activity` (`plugin_host.rs:43-45`) has a `server_id` column with no foreign key and is not deleted. The removal dialog (`ui/main.tsx:300`) counts workloads, relationships and history events. It does not mention plugin permissions, schedules or elevation grants, which are also removed.

**Scenario.** The owner permanently deletes a server that a plugin managed. The Plugin activity log still lists actions and details (workload names, outcomes) for the deleted server ID. Separately, the dialog does not tell the owner that the plugin's schedules and grants for that server will be lost.

**Recommended fix.** Add `DELETE FROM plugin_activity WHERE server_id=?1` to `delete_server_rows`, or keep it deliberately and document why. Add a test that inserts a row in every table with a server column and asserts that none survive. Name the plugin grants and schedules in the preview.

### 7. Low — "Candidate" is selectable for any server, and candidate-only paths then misbehave

**What.** The lifecycle select (`live-monitoring.tsx:27`) offers "Candidate", and `MonitoringPolicy::validate` accepts it, so any server can be demoted to a candidate. Two paths assume a candidate was discovered and never used:

- `release_candidate_host` (`monitoring.rs:350-379`) deletes the candidate through `delete_server_rows`, with no preview, when another server's host is edited to its alias, as long as it has no relationships. Its saved inventory (a candidate can also get one through `import_batch`, which matches by host) and its history are gone. Only an event on the other server records it.
- `adopt_candidate` (`monitoring.rs:319-344`) sets only `lifecycle = Active` and keeps `enabled`, `inventory_enabled` and `owner_offline`. The doc comment says "checks stay off until enabled". The form keeps `enabled` checked, though disabled, when the lifecycle changes away from Active, so a demoted monitored server keeps `enabled: true`.

**Scenario.** The owner demotes server X (with saved inventory and history) to Candidate to tidy the list. Later they edit server Y's host to X's alias. X is permanently deleted without the deletion dialog. Or: they add a server with X's alias. X is adopted as Active with `enabled: true`, and automatic checks and collection start at once without the owner enabling them.

**Recommended fix.** Do not offer Candidate as a target in the form, and reject `lifecycle = Candidate` in `set_monitoring` unless the record is already a candidate. In `adopt_candidate`, set `enabled = false` and `inventory_enabled = false`. In `release_candidate_host`, refuse (conflict) when the candidate has saved inventory or owner-authored history, as it already does for relationships.

### 8. Info — Deleted configured aliases come back within a minute

`tick_live` runs `discover_configured` every 60 s (`workspace/monitoring.rs:100-118`). A permanently deleted server whose alias is still in the SSH config reappears as a fresh candidate with no identity pin. It makes no contact, it is off the map (`activeMap` hides candidates), and the dialog warns that it may be rediscovered. This is consistent with the contract. Owners who want it gone have to use Ignore. Consider remembering deleted aliases, or saying in the dialog "use Ignore to stop rediscovery".

### 9. Info — The offline-alias proof counts authentications only

`verify_native_monitoring.mjs` asserts `offline_auth === 0` for the owner-offline alias. A TCP connection or a key exchange without authentication would not be counted. Since `ssh_target` refuses before any ssh process starts, I expect no connection, but the proof is weaker than the claim "never contacted". Have the fixture count accepted connections on the offline listener and assert zero.

## T034-progress claims

Confirmed by reading and/or the Rust tests at `838af86`:

- Configured aliases become candidates without any network connection: `configured_aliases` only reads the primary config file, at most 256 KiB, literal names only, at most 128 per pass. Each candidate's row, record and event are written in one transaction (`failed_candidate_policy_write_rolls_back_entire_candidate`). Identity is by alias only; nothing is merged by address.
- Owner-offline, candidate, archived and ignored servers are excluded from every contact path that goes through `ssh_target`, and from health probes (`configure_health`, `tick_health`). The exceptions are the race in finding 1 and finding 7's adoption side effect.
- Policy and host changes drain the in-flight contact and reject stale observations (`observe_monitoring` compare-and-set; `observations_are_transition_only_…`; `history_retention_is_bounded_and_endpoint_edits_…`). Exception: finding 1.
- A trusted replacement key pauses automatic collection until acceptance. Acceptance needs a fresh `Verified` check that returns exactly the accepted key, and OpenSSH trust files are never changed. Exception: finding 2 for the non-automatic paths.
- Transition-only events; an unchanged inventory refresh adds no event (`inventory.rs:392-426`); history is bounded to 200–10000 events and pruned on every insert, including straight after a lower limit is saved.
- Schema 2→3: a complete copy is published (sync + no-clobber rename) before any change, under a lock that survives the `COMMIT` (lock proof). On failure it rolls back and a later open retries (`tests/store.rs` two tests, both pass). A crash between publish and commit leaves a schema-2 store plus a valid copy (finding 5).
- Deletion removes events, edges, monitoring, grants, schedules and elevations. It does not remove plugin activity (finding 6). A deletion preview now exists in the native dialog, and the current journey script asserts it.

Could not check (native, not run by this review):

- The eight native journey stages in T034-progress, which were run on `dc66c0f`. The script has since gained the deletion-preview and Settings stages; I did not run it.
- The native restart and failure/recovery proof for criterion 5, and the native history-retention UI beyond the script's round-trip. T034-progress also lists these as not yet proven.
- Build/install of the updated release and owner acceptance.
