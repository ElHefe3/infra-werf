# F31 — Safety settings page

<!-- atlas-feature: {"id":"F31","scope":"S17","depends_on":["F29","F27"],"deferred":false} -->

## Work packet

**Outcome:** The owner sees every safety setting in one place, picks a profile, and changes policy only with the PIN.

**User journey:** Open Settings → Safety → see every rule with its default and what it protects → pick a profile or change one value after entering the PIN → see the loosened rules marked on the plugin or screen they affect → find each change in the activity log.

**Scope:** [S17](../scopes/S17-safety-settings-page.md). **Feature prerequisites:** [F29](F29-safety-policy.md), [F27](F27-interface-look.md) (the owner PIN, T065).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation.

Context: [D070](../discovery/D070-owner-adopts-pillars.md) records that only the owner may change policy, with the PIN. The page is split from the policy work so that the policy object and trust levels do not wait for the S14 gate; this page does, because it needs the PIN (T065). Activated by the owner on 2026-12-02.

## T072 — Profiles and the Safety settings page

<!-- atlas-ticket: {"id":"T072","feature":"F31","status":"done","depends_on":["T071","T065"],"evidence":"../evidence/T072-acceptance.md"} -->

**Pillars:** P2, P4, P5, P6

### Outcome and included work

Three profiles (*strict*, *balanced*, *open*) and a Settings → Safety page. Strict is the default and today's behaviour. The page lists each setting, its default and its current value, and marks anything loosened. Only the owner, with the PIN, can change it.

### Exclusions

Per-person policy (that is [F30](F30-layered-settings.md)); synchronising policy to a server.

### Implementation and contracts

A profile is a named set of values over the policy. Any single value may differ from its profile and the page shows it as "changed from profile". Loosened settings also show as a badge on the plugin page or screen they affect. A change writes an activity-log entry naming who changed what from what to what. The page shows the simple profile first, then the per-setting list, then raw values (P5). A plugin has no way to call the policy-changing commands.

**Ticket dependencies:** [T071](F29-safety-policy.md#t071--trust-levels-per-plugin), [T065](F27-interface-look.md).

### Acceptance criteria

- [x] A fresh install is on strict and every existing check passes.
- [x] Switching to balanced or open changes exactly the values each profile lists, and the page shows them.
- [x] Changing policy needs the PIN; with no PIN set, a change asks the owner to set one first.
- [x] Every loosened setting shows where it applies and is in the activity log.
- [x] The hostile-view suite passes under strict and under open.

### Verification

Rust tests; UI model tests; the hostile-view suite in both profiles; a native journey on the installed build.

### Evidence and closure

Built 2026-12-02; every criterion verified 2026-12-03 with T065 ([T072-acceptance](../evidence/T072-acceptance.md)). It was held open until scopes S14 and S16 passed, which S17 requires:
- `crates/atlas-core/src/profiles.rs` (three profiles, `Policy::loosened()`, 5 tests) and `policy_store.rs` (table `policy_state` in the workspace database, `policy_state()`, `policy_set_profile`, `policy_set_value`, strict on a missing or unreadable record, an activity-log entry for each change), with `tests/policy_store.rs` (5 tests).
- `src-tauri/src/workspace/policy.rs` and the commands `policy_state`, `policy_set_profile`, `policy_set_value` and `plugin_set_level`: main window only; a change needs a PIN that is set and entered, and with no PIN set it is refused with `denied`. The stored policy is put in force when a workspace opens.
- Settings → Safety page (`ui/safety.tsx`, `ui/safety-model.ts`, 5 tests): profile first, then plugin safety levels, then every setting with default, current value, what it protects and a mark, then the raw policy. The plugin page says how many safety settings are loosened.
- Native suite `scripts/verify_native_safety.mjs` (fresh install strict; refusal with no PIN and while locked; Balanced applies exactly its list and is logged; a hand-changed value is marked and logged; a plugin level raised and lowered and logged; the loosened note on the plugin page; strict restores everything) and the hostile-view suite passing under strict, under open (`ATLAS_TEST_PROFILE`) and without a profile.
- The owner accepted the balanced and open values on 2026-12-02 with three changes ([D075](../discovery/D075-profile-values-accepted.md)).
All 20 native suites passed on the release build of this work on 2026-12-02, though not in one unbroken run: file-changes, pack-map, plugin-views and plugin-backups each failed once on timing (a candidate re-discovered from the SSH config; a slow fixture command; a window closing past 5 seconds; two scheduled runs overlapping) and passed on rerun, and the first and last were fixed in the test scripts.
Closed 2026-12-03 once S14 and S16 passed ([S17-acceptance](../evidence/S17-acceptance.md)).

### Stop conditions

Stop if the page would let a plugin's code reach the policy-changing commands.
