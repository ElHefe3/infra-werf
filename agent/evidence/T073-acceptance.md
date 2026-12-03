# T073 acceptance — the layered settings store

Date: 2026-12-03. Feature: F30 / S16. Ticket: T073.
Revision: fe29cbf
Result: pass

Branch `docs/pillars`; nothing pushed. The owner reviewed the installed 0.1.16 build on their own workspace with the [S16 owner checklist](S16-owner-checklist.md) and ticked every box. The workspace was backed up first to `pre-0.1.16-install-20261203-134343`.

## Criteria

- **Resolution follows person, then workspace, then default, and respects a workspace lock.** `crates/atlas-core/tests/settings.rs` (order, lock, lockable and type checks); the native journey `scripts/verify_native_settings.mjs` (a locked workspace value overrides and blocks the own value). Owner: an own value shows "Your own choice"; a locked workspace value reads "Set by the workspace (locked)" and the number cannot be edited; removing it lets the own value answer again.
- **Every reading reports its source layer.** Each setting in Settings → General → Preferences shows its source ("Built-in default", "Your own choice", "Set by the workspace (locked)"); `ui/settings-model.ts` test for the labels. Owner confirmed.
- **A single-owner install behaves as before with no extra prompts.** Own values need no PIN; only the workspace value asks for it, as on the Safety page. Owner confirmed; no existing preference was moved.
- **Settings are stored with the workspace and survive a backup and restore.** Tables `setting_workspace` and `setting_person` live in the workspace database; the backup-and-reopen test in `tests/settings.rs`. Owner: values and sources unchanged after quitting and reopening.

## Checks

223 Rust tests and 58 UI tests pass; the full native suite (21 steps, including `settings`) passed on the release build of this code, with two screenshot timeouts (plugin-jobs, safety) passing on rerun. `safety` and `settings` passed again on the 0.1.16 binary.

## Recheck, 2026-12-03

The first review was ticked in a run of InfraWerf whose Settings had no Preferences section (and no Safety page), so the workspace-value steps could not have been done then; the workspace database held no workspace value and an empty queue. Cause not found; Settings now names any missing built-in section (`512cdfd`). The steps were redone by the owner on 0.1.16-0.1.18 and checked in the workspace database and on screen:

- Steps 1-3: the owner's own value 90, then the workspace value 90 locked by the owner, with one queued change; the screen read "Set by the workspace (locked)", "Workspace value: 90, locked." and the top bar "Not yet shared (1)".
- Step 4: the value, its source and the queued change were unchanged after several restarts and the upgrades to 0.1.17 and 0.1.18.
- Step 5: Remove workspace value asked for the PIN (the owner entered it) and removed the workspace value; the removal was queued as a change with the owner as actor. By then the owner had also cleared their own value (the setting was on the built-in default), so "your own value answers again" was not seen in this run; the native journey covers it. The owner then set and removed an unlocked workspace value of 100, both queued.

Afterwards, as the owner asked, the settings and queue tables were emptied to match the pre-0.1.16 backup (the current database was backed up first to `pre-settings-restore-20261203-230954`); the integrity check passed and the "Not yet shared" mark is gone.
