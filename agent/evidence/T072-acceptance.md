# T072 acceptance — profiles and the Safety settings page

Date: 2026-12-03. Feature: F31 / S17. Ticket: T072.
Revision: 2ff1cff
Result: pass

Branch `docs/pillars`; nothing pushed.

## Criteria

- **A fresh install is on strict and every existing check passes.** `tests/policy_store.rs` and the native Safety suite. All 20 native suites passed on the release build (2026-12-02), not in one unbroken run; file-changes, pack-map, plugin-views and plugin-backups each failed once on timing and passed on rerun (F31 notes). Rust, contract, type and UI checks pass.
- **Balanced or open changes exactly the values each lists, and the page shows them.** Accepted values in [D075](../discovery/D075-profile-values-accepted.md). The Safety suite checks Balanced loosens exactly its 12 settings and nothing else moves.
- **Changing policy needs the PIN; with no PIN set a change asks the owner to set one first.** Refused with `denied` and the page says "Set a PIN first"; refused with `pin_required` while locked; the page asks for the PIN and retries.
- **Every loosened setting shows where it applies and is in the activity log.** Marks on the Safety page ("Loosened by profile", "Changed from profile"), a loosened count on each plugin page, and activity entries "Safety profile/setting/level changed by you" with old and new values.
- **The hostile-view suite passes under strict and under open.** Passed under strict, under open (hostile plugin at the trusted level) and with no profile set.
- **Installed build, owner's workspace.** Verified with T065 on 2026-12-03 ([T065-acceptance](T065-acceptance.md)): PIN prompt on a change, 12 settings loosened, the activity entry, and back to Strict.

Plugin levels are now changed only through the PIN-gated `plugin_set_level` command on this page, which completes T071's native journey (raised to trusted and lowered again, both logged).
