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

The workspace changes made during the review stay queued as "Not yet shared" on the owner's workspace, since no server exists. The settings and queue tables can be restored from `pre-0.1.16-install-20261203-134343` if the owner wants the mark gone.
