# F30 — Layered settings

<!-- atlas-feature: {"id":"F30","scope":"S16","depends_on":["F12","F28"],"deferred":false} -->

## Work packet

**Outcome:** A setting resolves through three layers (built-in default, workspace, person), and a change to a shared setting that no server has accepted yet is shown honestly.

**User journey:** Change the theme → it is stored for you → a workspace sets a house style → your own choice still wins where the workspace allows it → change a shared setting while offline → see it marked "not yet shared" on the setting and on the map until a server accepts it.

**Scope:** [S16](../scopes/S16-safety-policy-and-layered-settings.md). **Feature prerequisites:** [F12](F12-release-acceptance.md), [F28](F28-server-design.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation.

Context: [D070](../discovery/D070-owner-adopts-pillars.md) settled the layers, that the server wins on shared settings, and that the local workspace stays usable without a server. No server exists yet, so this feature builds the local layers and the contract a server would use. Activated by the owner on 2026-12-02.

## T073 — The layered settings store

<!-- atlas-ticket: {"id":"T073","feature":"F30","status":"done","depends_on":["T026"],"evidence":"../evidence/T073-acceptance.md"} -->

**Pillars:** P6, P2, P7

### Outcome and included work

One settings store in `atlas-core` that resolves each setting from the built-in default, the workspace layer and the person layer, with a per-setting rule for whether the person may override the workspace value.

### Exclusions

A server; accounts; moving existing preferences (look, theme) unless the owner asks, and never silently.

### Implementation and contracts

Each setting declares its type, its default, its layer, and whether a workspace may lock it. Resolution order is person, then workspace, then default, except where the workspace has locked the setting. The workspace and person layers are stored beside the workspace database and included in its backups. A reading returns the value and the layer it came from, so the interface can show where a value comes from. On a single-owner install the owner is the only person and nothing asks for more.

**Ticket dependencies:** [T026](F12-release-acceptance.md).

### Acceptance criteria

- [x] Resolution follows the order above and respects a workspace lock.
- [x] Every reading reports its source layer.
- [x] A single-owner install behaves as before with no extra prompts.
- [x] Settings are stored with the workspace and survive a backup and restore.

### Verification

Rust tests for resolution and locking; a restore test; UI model test for the source label.

### Evidence and closure

Built 2026-12-02: `crates/atlas-core/src/settings.rs` (tables `setting_workspace`, `setting_person` in the workspace database, so they travel with its backups) and `tests/settings.rs` (7 tests: defaults, order, lock, lockable and type checks, actor on workspace changes, backup copy and reopen, bad stored value ignored). Two built-in settings exist only to exercise the store; no existing preference was moved. Added the same day: TypeScript contracts for readings, Tauri commands `settings_state`, `setting_set` and `setting_clear` (the owner's own layer only; workspace values and locks have no interface until the owner PIN gate, T072), client methods, and `ui/settings-model.ts` with its test for the source label. A Preferences section (`builtin.app-settings.preferences`, General page, `ui/layered-settings.tsx`) shows each setting with its source label and is read-only while locked. Added 2026-12-03 (`1a8b8ac`): each reading also reports the workspace value and whether it can be locked; Preferences sets or removes the workspace value, with an optional lock, through `workspace_setting_set` and `workspace_setting_clear` (main window, PIN required as for the Safety page; with no PIN set the page says to set one). The native journey `scripts/verify_native_settings.mjs` (suite step `settings`) passes: defaults, an own value and back, the PIN gate, a locked workspace value overriding and blocking the own value, and the values after a restart. The owner accepted it on the installed 0.1.16 build on 2026-12-03 ([T073-acceptance](../evidence/T073-acceptance.md)).

### Stop conditions

Stop if existing preferences cannot move without losing the owner's current choices.

## T074 — Shared-setting sync contract and the "not yet shared" state

<!-- atlas-ticket: {"id":"T074","feature":"F30","status":"done","depends_on":["T073","T069"],"evidence":"../evidence/T074-acceptance.md"} -->

**Pillars:** P1, P4, P6, P7

### Outcome and included work

A written sync contract between the desktop app and a future server, a local queue for changes to shared settings, and the "not yet shared" and "offline" states in the interface, tested against a stand-in server.

### Exclusions

The real server; the certificate authority; OIDC.

### Implementation and contracts

The contract describes changes, acknowledgements, rejections and the server's current value, and names the actor on every change. The queue keeps a change until a server accepts it, shows it as "not yet shared", and drops or replaces it when the server's value wins (server wins on shared settings). The map shows an offline or out-of-sync state for the workspace in the same way as for a machine (P1). The local workspace stays fully usable when no server is reachable.

**Ticket dependencies:** [T073](#t073--the-layered-settings-store), [T069](F28-server-design.md).

### Acceptance criteria

- [x] With no server, the app works and shared changes show "not yet shared".
- [x] Against the stand-in server, accepted, rejected and conflicting changes each end in a visible state.
- [x] The map shows when the workspace is offline or out of sync.
- [x] Every change carries the actor who made it.

### Verification

Rust tests with the stand-in server; UI model tests; a native journey with the server stopped and started.

### Evidence and closure

Code built 2026-12-02 ahead of T073's closure (status stays todo until T073 is done): contract in [SYNC-CONTRACT.md](../SYNC-CONTRACT.md); `crates/atlas-core/src/sync.rs` (queue in the workspace database, five workspace states, `StandInServer`); `tests/sync.rs` (6 tests); command `sync_status`; a status line in Preferences. The map's top bar now shows a mark for every state except local only (`syncBadge` in `ui/settings-model.ts`, tested; drawn in `ui/main.tsx`, not yet seen in the running app). Added 2026-12-03: the base revision (`ff72011`): each change records the last server revision this PC saw for its key; accepted changes rebase later queued changes; the stand-in decides conflicts by it, and an existing workspace gains the column on open (3 more tests in `tests/sync.rs`). Refused and replaced changes are listed in Preferences with Dismiss (`sync_dismiss`), and the map's mark refreshes on every shared-setting change (`1a8b8ac`). A stand-in server is compiled only with the `standin-sync` feature, which the installer build never enables; the native journey runs against it and passes: not yet shared across a restart, offline with the server off, shared with it on and the owner as actor, a refused change out of sync until dismissed, and another person's newer value replacing the local one. It also checks the release build answers `not_found` to the stand-in commands. The owner accepted the contract and the states on the installed 0.1.16 build on 2026-12-03 ([T074-acceptance](../evidence/T074-acceptance.md)).

### Stop conditions

Stop if the contract needs a key or secret to be sent to the server.
