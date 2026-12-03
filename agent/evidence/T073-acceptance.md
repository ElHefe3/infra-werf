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
