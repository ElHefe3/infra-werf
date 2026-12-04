# S14 acceptance — interface look and layout

Date: 2026-12-03. Scope: S14. Features: F27. Tickets: T059–T067.
Revision: 237152c
Result: pass

The owner reviewed the installed builds 0.1.13 (T065), 0.1.14 and 0.1.15 on their own workspace, against the real server `lab-server-4` and a Docker server for the Containers plugin, using the [S14 owner checklist](S14-owner-checklist.md). Each workspace was backed up before each install. Branch `docs/pillars`; nothing pushed.

## Tickets

| Ticket | Evidence |
| --- | --- |
| T059 liquid glass | [T059-acceptance](T059-acceptance.md) |
| T060 dark theme | [T060-acceptance](T060-acceptance.md) |
| T061 canvas-first layout | [T061-acceptance](T061-acceptance.md) |
| T062 menu pop-outs disabled | [T062-acceptance](T062-acceptance.md) |
| T063 relationship lines | [T063-acceptance](T063-acceptance.md) |
| T064 Apps tab tiles and icons | [T064-acceptance](T064-acceptance.md) |
| T065 owner PIN | [T065-acceptance](T065-acceptance.md) |
| T066 Settings pages and plugin screen | [T066-acceptance](T066-acceptance.md) |
| T067 a view reads its own job results | [T067-acceptance](T067-acceptance.md) |

## Gate

| Gate item | Result |
| --- | --- |
| The owner accepts the glass and classic looks, in light and dark, on the installed build against a real server. | Pass: T059 and T060, on the installed 0.1.14 and 0.1.15 builds, with `lab-server-4`. |
| The map keeps most of the window at the default size; supporting panels can be hidden and brought back in the same way. | Pass: T061 (`verify_desktop` measures the map panel at 1280×820; owner confirmed menu and inspector hide and return the same way). |
| No behaviour, data or access boundary changes beyond what F27 lists. | Pass: the changes beyond look and layout are the ones F27 lists: the PIN gate (T065), cached discovery and icons (T064), install over an installed plugin through the reviewed update path (T066), and `GET jobs` gated by `read_saved_state` (T067). The two fixes made during acceptance only change layout: Lock now inside the workspace dialog (`615aebd`), and the plugin list's remove confirmation kept inside its row (`7a95d96`). |

## Findings

- Lock now was covered by an open workspace dialog (found in T065): fixed in `615aebd`, in 0.1.14.
- The plugin list's remove confirmation covered the row (found in T066): fixed in `7a95d96`, in 0.1.15.
- On 0.1.14 the owner's screenshot showed no Safety page in Settings; on 0.1.15 it is there. Not reproduced; cause unknown.
- An idle Files session locks at about the same moment the 5-minute PIN unlock ends (T065). Recorded, not changed. Explained 2026-12-03: two separate 5-minute timers. A Files session closes after 5 minutes without activity (`crates/atlas-core/src/files.rs`, with a 30-minute absolute limit); the PIN unlock lasts 5 minutes (`pin.rs`, `UNLOCK_FOR`) and its expiry closes nothing (only Lock now closes sessions). Unlocking and opening Files together starts both at once. Not a bug; the idle limit is a security choice and can change only on the owner's decision.
