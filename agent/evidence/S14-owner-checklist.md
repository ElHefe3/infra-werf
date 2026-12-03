# S14 — Owner checklist for the interface look (T059–T064, T066, T067)

Not evidence yet: this is what the owner runs. Each ticket's results become `T0xx-acceptance.md`. T065 is already accepted ([T065-acceptance](T065-acceptance.md)).

**Build:** InfraWerf 0.1.14, `target\release\bundle\nsis\InfraWerf_0.1.14_x64-setup.exe`, built 2026-12-03 from `bcdb9aa` plus the version bump (adds Lock now inside the workspace dialog, `615aebd`). Installer SHA-256 `5A3572E9509B189BBBB2D4FA5911E54F20119F97311E72052BEFF4207A115827`. On this binary `verify_desktop`, `verify_native_apps`, `verify_native_plugin_install`, `verify_native_plugin_update`, `verify_native_plugin_views` and `verify_native_safety` pass. Installed 2026-12-03 10:49 over 0.1.13 (silent NSIS, exit 0) to `%LOCALAPPDATA%\InfraWerf`; installed `atlas-native.exe` SHA-256 `A3F39B5C648A51B02710D9829641B2D0BAB4732485F28DD376A3C9AA91C79E21`. It differs from the tested `target\release` binary only in Tauri's 3-byte bundle-type marker (`NSS` instead of `UNK`).
**Workspace:** your own, backed up first to `%APPDATA%\dev.atlas.workspace\pre-0.1.14-install-20261203-104912` (`atlas.sqlite3`, its inert journal, `pin.json`; SHA-256 in `SHA256SUMS`, matching the live files at the time of copy).
**Servers:** `lab-server-4` for the Apps tab; any server running Docker for T067. Nothing here changes a server except running the Containers plugin's own job, which only reads.

Already covered by the automated native journeys on the release build, so you only need to judge what a script cannot: layout at 1280×820 and the map's height, no detach controls, Ctrl+B, menu reset (`verify_desktop`); tiles opening an isolated window over SSH (`verify_native_apps`); install over an installed plugin, newer/older/asks-for-more (`verify_native_plugin_install`, `verify_native_plugin_update`); a view without `read_saved_state` getting `not_granted` (`verify_native_plugin_views`).

## T059 — Liquid glass

- [ ] Glass (the default): the desktop shows through the window background, blurred; panels stay readable.
- [ ] The top-bar button says what it will do ("Classic look"); click it: the classic look is solid and otherwise looks as before.
- [ ] Quit and reopen: your look choice is kept.
- [ ] Windows Settings → Accessibility → Visual effects → Transparency effects **off**: InfraWerf's main panels become solid. Turn it back on afterwards.
- [ ] Resizing the window with glass on is not noticeably slow.

## T060 — Dark theme

In both looks, light and dark:

- [ ] Text, status pills, buttons, inputs, dialogs and map relationship labels are all legible.
- [ ] The theme button names its action. Before you have ever chosen, it followed Windows' app mode (only checkable on a fresh workspace; say so if you skip it).

## T061 — Canvas-first layout

- [ ] The map fills the window below the top bar; counts and Add server sit in the top bar; no taglines or bottom footer.
- [ ] Hide the menu and the inspector with the round button inside each; bring each back with its floating button. They behave the same way.
- [ ] A save confirmation floats over the content and fades after about 3 s; an error stays until dismissed.
- [ ] Nothing in the main window looks too small to read.

## T062 — No detachable menu categories

- [ ] No detach button on any menu category, and no floating menu panel appears after a restart.
- [ ] Collapsing a category, Ctrl+B and Settings → reset layout still work.

## T063 — Relationship lines on your map

- [ ] On a server with several relationships, each line leaves from its own point on the side facing the other server.
- [ ] No two labels overlap and no label sits on a card.
- [ ] A relationship to a server above or below uses the card's top or bottom.
- [ ] Drag from a card's left or right handle to another card: drawing a new relationship still works (remove it afterwards if you do not want it).

## T064 — Apps tab on `lab-server-4`

- [ ] Open the Apps tab, close the workspace, reopen it: the known apps show at once, before discovery finishes.
- [ ] Apps with a favicon show it; the others show a coloured letter tile; tiles keep one size.
- [ ] Open a tile: SSH is checked and the isolated app window opens.
- [ ] In dark mode, the dropdowns (e.g. in the manual port entry) are legible.
- [ ] Plugin pages in dark mode: command boxes, activity table, job logs and the remove panel have no light backgrounds.

## T066 — Settings pages and the plugin screen

- [ ] Settings shows a page list (General, PIN, Safety, Plugins, Plugin activity); each page shows only its own sections; leaving Settings and coming back keeps the last page.
- [ ] The plugin list is compact: name, version, status, Configure and Remove.
- [ ] A plugin's page leads with status and actions; server permissions are one row per server with All / None; the rest is in collapsed sections.
- [ ] Remove from the list takes two clicks with the confirmation (Cancel at the confirmation if you want to keep it).

## T067 — Containers plugin shows live data

Install or update to Containers 1.2.0 from `a new folder\infrawerf-containers\plugin` if it is not already installed; grant it on a Docker server, including **Read saved state**.

- [ ] Schedule its job (or wait for the schedule); after a run, the plugin's Containers tab shows container tiles with state, health and image, without pressing Run.
- [ ] Remove the Read saved state grant: the tab says it is not granted instead of showing data. Grant it again.

## Reply

Tell me which boxes passed, which you skipped, and anything that looked wrong. I write one acceptance file per ticket and close those that pass; when all eight pass, S14 is complete.
