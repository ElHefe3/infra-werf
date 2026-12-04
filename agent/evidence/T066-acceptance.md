# T066 acceptance — Settings pages and the plugin screen on the installed build

Date: 2026-12-03. Feature: F27 / S14. Ticket: T066.
Revision: 237152c
Result: pass

The owner ran the [S14 owner checklist](S14-owner-checklist.md) on the installed 0.1.14 build (installer SHA-256 `5A3572E9…7115827`) and finished it with the recheck on the installed 0.1.15 build (installer SHA-256 `04915312…F964E43E49`, installed `atlas-native.exe` SHA-256 `334B0B9C…E5D5A357`), on their own workspace (backed up before each install: `pre-0.1.14-install-20261203-104912`, `pre-0.1.15-install-20261203-112252`). The ticked checklist is the record of their answers; they confirmed the recheck with "lgtm". Branch `docs/pillars`; nothing pushed.

## Criteria

| Criterion | Result |
| --- | --- |
| Each Settings page shows only its own sections; switching pages keeps the last page while InfraWerf runs. | Pass (owner). On 0.1.15 the page list shows General, PIN, Safety, Plugins and Plugin activity. |
| A plugin can be removed from the list or its page in two clicks, with the confirmation. | Pass (owner). The list-row confirmation was drawn over the row on 0.1.14; fixed in `7a95d96` and confirmed by the owner on 0.1.15, and checked by `verify_native_plugin_install` (confirmation inside the row below the name; Keep it keeps the plugin). |
| Installing a newer version of an installed plugin replaces it; an update that asks for more switches it off until reviewed; an older version is refused with a pointer to Update. | Pass: `verify_native_plugin_install` and `verify_native_plugin_update` on the 0.1.14 release binary; `crates/atlas-core/tests/plugin_install.rs`. |
| The native journeys pass with the new pages. | Pass: all native journeys were updated in `8375ee3` (T070); on 0.1.15 `verify_native_plugin_install` and `verify_native_safety` pass, and the other plugin journeys passed on 0.1.14. |

## Notes

Finding fixed during acceptance: the plugin list's remove confirmation covered the row (`7a95d96`). The owner's 0.1.14 screenshot showed no Safety page in the list; on 0.1.15 the owner confirmed it is there. The cause on 0.1.14 was not found; the same 0.1.14 binary showed Safety in `verify_native_safety`.
