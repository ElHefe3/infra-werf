# T074 acceptance — shared-setting sync contract and the "not yet shared" state

Date: 2026-12-03. Feature: F30 / S16. Ticket: T074.
Revision: fe29cbf
Result: pass

Branch `docs/pillars`; nothing pushed. The owner reviewed the installed 0.1.16 build on their own workspace with the [S16 owner checklist](S16-owner-checklist.md), the native journey's screenshots and the contract, and ticked every box.

## Criteria

- **With no server, the app works and shared changes show "not yet shared".** Owner: after a workspace change the map's top bar shows "Not yet shared (n)" and Preferences says "Not yet shared: n changes waiting for a server", still there after a restart. The installed build has no stand-in server (the release check in the settings journey gets `not_found`).
- **Against the stand-in server, accepted, rejected and conflicting changes each end in a visible state.** `crates/atlas-core/tests/sync.rs` (9 tests, including the base revision, rebasing and the upgrade of an existing workspace) and the native journey against the stand-in (`standin-sync` builds only): shared when accepted, "Out of sync" with "the server refused it (…)" until dismissed, and "the server's value won (revision n); your value was replaced" with Dismiss. The owner accepted the wording from `not-yet-shared.png` and `replaced.png` in `.tools\native-settings-proof-696a1652-a02e-4bed-bc9f-073614fc703a`.
- **The map shows when the workspace is offline or out of sync.** The journey shows "Server offline (n)" with the stand-in switched off and "Out of sync" after a refusal; `syncBadge` tests in `ui/settings-model.ts`.
- **Every change carries the actor who made it.** The queue records the actor; the journey sees the owner as actor on the accepted change; the contract requires it on every change.

## Contract

The owner accepted [SYNC-CONTRACT.md](../SYNC-CONTRACT.md), including the base revision, as the contract a future server must speak. No key or secret is sent to the server.

## Left behind

Nothing: the queued changes were cleared after the recheck below, at the owner's request.

## Recheck, 2026-12-03

The first review was ticked in a run of InfraWerf whose Settings had no Preferences section (and no Safety page), so the workspace-value steps could not have been done then; the workspace database held no workspace value and an empty queue. Cause not found; Settings now names any missing built-in section (`512cdfd`). The steps were redone by the owner on 0.1.16-0.1.18 and checked in the workspace database and on screen:

- Steps 1-3: the owner's own value 90, then the workspace value 90 locked by the owner, with one queued change; the screen read "Set by the workspace (locked)", "Workspace value: 90, locked." and the top bar "Not yet shared (1)".
- Step 4: the value, its source and the queued change were unchanged after several restarts and the upgrades to 0.1.17 and 0.1.18.
- Step 5: Remove workspace value asked for the PIN (the owner entered it) and removed the workspace value; the removal was queued as a change with the owner as actor. By then the owner had also cleared their own value (the setting was on the built-in default), so "your own value answers again" was not seen in this run; the native journey covers it. The owner then set and removed an unlocked workspace value of 100, both queued.

Afterwards, as the owner asked, the settings and queue tables were emptied to match the pre-0.1.16 backup (the current database was backed up first to `pre-settings-restore-20261203-230954`); the integrity check passed and the "Not yet shared" mark is gone.
