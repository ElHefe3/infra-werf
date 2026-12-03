# T063 acceptance — separate relationship lines on the installed build

Date: 2026-12-03. Feature: F27 / S14. Ticket: T063.
Revision: 5f84775
Result: pass

Installed InfraWerf 0.1.14 (NSIS installer SHA-256 `5A3572E9…7115827`, installed `atlas-native.exe` SHA-256 `A3F39B5C…1C79E21`) on the owner's PC over 0.1.13, opened on the owner's own workspace (backed up first to `pre-0.1.14-install-20261203-104912`, with SHA-256 sums). The owner ran the [S14 owner checklist](S14-owner-checklist.md) themselves and ticked every box for this ticket; the ticked checklist is the record of their answers. Branch `docs/pillars`; nothing pushed.

Automated journeys on the tested release binary (identical to the installed one apart from Tauri's 3-byte bundle-type marker): `verify_desktop`, `verify_native_apps`, `verify_native_plugin_install`, `verify_native_plugin_update`, `verify_native_plugin_views` and `verify_native_safety` passed on 2026-12-03.

## Criteria

| Criterion | Result |
| --- | --- |
| Several relationships from one server leave from separate points, and no two labels overlap or sit on a card. | Pass (owner, on the real map). |
| A relationship to a server below or above uses the bottom or top of the card. | Pass (owner). |
| Drawing a new relationship still works. | Pass (owner). |

## Notes

During the same review the owner found the plugin list's remove confirmation drawn over the row (T066); it does not affect this ticket.
