# S14 — Owner checklist for the interface look (T059–T064, T066, T067)

Not evidence yet: this is what the owner runs. Each ticket's results become `T0xx-acceptance.md`. T065 is already accepted ([T065-acceptance](T065-acceptance.md)).

**Build:** InfraWerf 0.1.14, `target\release\bundle\nsis\InfraWerf_0.1.14_x64-setup.exe`, built 2026-12-03 from `bcdb9aa` plus the version bump (adds Lock now inside the workspace dialog, `615aebd`). Installer SHA-256 `5A3572E9509B189BBBB2D4FA5911E54F20119F97311E72052BEFF4207A115827`. On this binary `verify_desktop`, `verify_native_apps`, `verify_native_plugin_install`, `verify_native_plugin_update`, `verify_native_plugin_views` and `verify_native_safety` pass. Installed 2026-12-03 10:49 over 0.1.13 (silent NSIS, exit 0) to `%LOCALAPPDATA%\InfraWerf`; installed `atlas-native.exe` SHA-256 `A3F39B5C648A51B02710D9829641B2D0BAB4732485F28DD376A3C9AA91C79E21`. It differs from the tested `target\release` binary only in Tauri's 3-byte bundle-type marker (`NSS` instead of `UNK`).
**Workspace:** your own, backed up first to `%APPDATA%\dev.atlas.workspace\pre-0.1.14-install-20261203-104912` (`atlas.sqlite3`, its inert journal, `pin.json`; SHA-256 in `SHA256SUMS`, matching the live files at the time of copy).
**Servers:** `lab-server-4` for the Apps tab; any server running Docker for T067. Nothing here changes a server except running the Containers plugin's own job, which only reads.

Already covered by the automated native journeys on the release build, so you only need to judge what a script cannot: layout at 1280×820 and the map's height, no detach controls, Ctrl+B, menu reset (`verify_desktop`); tiles opening an isolated window over SSH (`verify_native_apps`); install over an installed plugin, newer/older/asks-for-more (`verify_native_plugin_install`, `verify_native_plugin_update`); a view without `read_saved_state` getting `not_granted` (`verify_native_plugin_views`).

## T059 — Liquid glass

- [x] Glass (the default): the desktop shows through the window background, blurred; panels stay readable.
- [x] The top-bar button says what it will do ("Classic look"); click it: the classic look is solid and otherwise looks as before.
- [x] Quit and reopen: your look choice is kept.
- [x] Windows Settings → Accessibility → Visual effects → Transparency effects **off**: InfraWerf's main panels become solid. Turn it back on afterwards.
- [x] Resizing the window with glass on is not noticeably slow.

## T060 — Dark theme

In both looks, light and dark:

- [ ] Text, status pills, buttons, inputs, dialogs and map relationship labels are all legible.
- [x] The theme button names its action. Before you have ever chosen, it followed Windows' app mode (only checkable on a fresh workspace; say so if you skip it).

## T061 — Canvas-first layout

- [x] The map fills the window below the top bar; counts and Add server sit in the top bar; no taglines or bottom footer.
- [x] Hide the menu and the inspector with the round button inside each; bring each back with its floating button. They behave the same way.
- [x] A save confirmation floats over the content and fades after about 3 s; an error stays until dismissed.
- [x] Nothing in the main window looks too small to read.

## T062 — No detachable menu categories

- [x] No detach button on any menu category, and no floating menu panel appears after a restart.
- [x] Collapsing a category, Ctrl+B and Settings → reset layout still work.

## T063 — Relationship lines on your map

- [x] On a server with several relationships, each line leaves from its own point on the side facing the other server.
- [x] No two labels overlap and no label sits on a card.
- [x] A relationship to a server above or below uses the card's top or bottom.
- [x] Drag from a card's left or right handle to another card: drawing a new relationship still works (remove it afterwards if you do not want it).

## T064 — Apps tab on `lab-server-4`

- [x] Open the Apps tab, close the workspace, reopen it: the known apps show at once, before discovery finishes.
- [x] Apps with a favicon show it; the others show a coloured letter tile; tiles keep one size.
- [x] Open a tile: SSH is checked and the isolated app window opens.
- [x] In dark mode, the dropdowns (e.g. in the manual port entry) are legible.
- [x] Plugin pages in dark mode: command boxes, activity table, job logs and the remove panel have no light backgrounds.

## T066 — Settings pages and the plugin screen

- [x] Settings shows a page list (General, PIN, Safety, Plugins, Plugin activity); each page shows only its own sections; leaving Settings and coming back keeps the last page.
- [x] The plugin list is compact: name, version, status, Configure and Remove.
- [x] A plugin's page leads with status and actions; server permissions are one row per server with All / None; the rest is in collapsed sections.
- [x] Remove from the list takes two clicks with the confirmation (Cancel at the confirmation if you want to keep it).

## T067 — Containers plugin shows live data

Install or update to Containers 1.2.0 from `a new folder\infrawerf-containers\plugin` if it is not already installed; grant it on a Docker server, including **Read saved state**.

- [x] Schedule its job (or wait for the schedule); after a run, the plugin's Containers tab shows container tiles with state, health and image, without pressing Run.
- [x] Remove the Read saved state grant: the tab says it is not granted instead of showing data. Grant it again.

## Recheck on 0.1.15 (T060, T066)

**Build:** InfraWerf 0.1.15, installer SHA-256 `049153126854BCAF5FF98B065B59EA94E8475FDA8C1981AC473F32F964E43E49`, built 2026-12-03 from `7a95d96` plus the version bump; adds the plugin-list remove confirmation fix. `verify_native_plugin_install` (with the new list-row check) and `verify_native_safety` pass on it. Installed 2026-12-03 11:22 over 0.1.14 (silent NSIS, exit 0); installed `atlas-native.exe` SHA-256 `334B0B9C7D44861D06CF95DFFD2C8333F962068DE731644109616183E5D5A357`. Workspace backed up first to `pre-0.1.15-install-20261203-112252` (SHA-256 in `SHA256SUMS`).

- [ ] T066: Settings → Plugins → Remove on a plugin's row: the confirmation sits inside the row below the name, covers nothing, and is readable in dark mode. Press Keep it.
- [ ] T060: text, status pills, buttons, inputs, dialogs and map relationship labels are legible in dark, in both looks (the box above left unticked).
- [ ] The Settings page list shows **Safety** between PIN and Plugins.

## Reply

Tell me which boxes passed, which you skipped, and anything that looked wrong. I write one acceptance file per ticket and close those that pass; when all eight pass, S14 is complete.
