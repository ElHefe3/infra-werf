# T062 acceptance — menu pop-outs disabled on the installed build

Date: 2026-12-03. Feature: F27 / S14. Ticket: T062.
Revision: 5f84775
Result: pass

Installed InfraWerf 0.1.14 (NSIS installer SHA-256 `5A3572E9…7115827`, installed `atlas-native.exe` SHA-256 `A3F39B5C…1C79E21`) on the owner's PC over 0.1.13, opened on the owner's own workspace (backed up first to `pre-0.1.14-install-20261203-104912`, with SHA-256 sums). The owner ran the [S14 owner checklist](S14-owner-checklist.md) themselves and ticked every box for this ticket; the ticked checklist is the record of their answers. Branch `docs/pillars`; nothing pushed.

Automated journeys on the tested release binary (identical to the installed one apart from Tauri's 3-byte bundle-type marker): `verify_desktop`, `verify_native_apps`, `verify_native_plugin_install`, `verify_native_plugin_update`, `verify_native_plugin_views` and `verify_native_safety` passed on 2026-12-03.

## Criteria

| Criterion | Result |
| --- | --- |
| No detach control or floating menu appears, including with a previously saved layout. | Pass: `verify_desktop`, and the owner saw none after a restart. |
| Hiding the menu, Ctrl+B, collapsing categories and resetting the layout still work. | Pass: `verify_desktop` and the owner. |

## Notes

During the same review the owner found the plugin list's remove confirmation drawn over the row (T066); it does not affect this ticket.
