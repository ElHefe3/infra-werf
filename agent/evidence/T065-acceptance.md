# T065 acceptance — owner PIN on the installed build

Date: 2026-12-03. Feature: F27 / S14. Ticket: T065.
Revision: 2ff1cff
Result: pass

Installed InfraWerf 0.1.13 (NSIS installer SHA-256 `DBCC3C71…B6FB087`, installed `atlas-native.exe` SHA-256 `01FC6619…2A33D4`) on the owner's PC, opened on the owner's own workspace against the real server `lab-server-4`. Branch `docs/pillars`; nothing pushed.

## How it was run

The owner asked for the checks to be run for them ("continue, I am willing to risk this"). The owner's workspace was backed up first (`pre-0.1.13-install-20261203-000315`, with SHA-256 sums). The owner's `pin.json` was moved aside and a test PIN generated for the run, never shown in chat. The installed app was started with a local debugging connection and driven step by step. Afterwards the test PIN and its attempts file were deleted, the owner's `pin.json` was restored (SHA-256 matches the backup), and the app was reopened with the normal launcher.

`spare-pc`, named in the checklist, is an unactivated SSH-config candidate in this workspace, so InfraWerf does not contact it; `lab-server-4` (active, reachable) was used instead. Every step only read: no file was changed, nothing was typed in the Terminal, no service was controlled and no sudo was used.

## Criteria

| Criterion | Result |
| --- | --- |
| 1. Locked, protected views refuse until the PIN is entered, then work for 5 minutes | Pass. Locked, Files asked for the PIN; Cancel opened nothing; the PIN opened the file list (unlocked for 299 s). Terminal connected, a workload's details (`archlinux-keyring-wkd-sync.service`) and an application (Port 80) opened without asking again. `files_open` is the gated call; `files_prepare` only issues a ticket. |
| 2. Fingerprints and app details masked until unlocked, hidden again when the unlock ends | Pass. Locked, app details asked for the PIN and showed nothing. Unlocked, the fingerprint stayed masked until Show; app details showed. When the unlock ran out (301 s), app details hid; with the Files session kept active, the fingerprint was masked again within 30 s of expiry while the session stayed open (D067). |
| 3. Only a salted hash stored; wrong PINs rate limited, also across a restart; removing `pin.json` removes the PIN | Pass. `pin.json` holds `hash`, `iterations`, `salt`, `version`; the PIN text is not in it. After 5 wrong PINs a 29 s wait began and even the right PIN was refused. After a real quit and restart the count (6) and the wait (51 s) were still there. With `pin.json` moved away, the app reported no PIN. |
| 4. "Lock now" closes open Files, Terminal, workload details and application windows | Pass. With all four open, Lock now closed the application's tunnel (and window), Terminal showed Locked, and the file list and workload result were cleared. |
| 5. Without a PIN, nothing changes | Pass. With no PIN, Files opened on `lab-server-4` with no prompt and the fingerprint shown in full. |

## Findings, not blocking

- **Lock now is covered by the workspace dialog.** While a server's workspace is open, the top-bar Lock now button cannot be clicked; the owner must close the workspace first. Lock now itself works. Fixed in `615aebd`: the workspace dialog has its own Lock now button, covered by step 9 of `scripts/verify_native_safety.mjs` (passed on the release build). Not yet in an installed build.
- **Files and the PIN share a 5-minute clock.** An idle Files session locks itself at about the same time the unlock ends, so masking is usually seen as the session closing.

## Also verified (T072)

On the same run, Settings → Safety showed Strict and nothing loosened; choosing Balanced while locked asked for the PIN, then showed "Balanced profile in force" and 12 settings loosened; Plugin activity listed "Safety policy · Safety profile changed by you · strict -> balanced (12 settings differ from strict, 0 before)"; the profile was set back to Strict. See [T072-acceptance](T072-acceptance.md).

Screenshots and step logs: `.tools/owner-pin/` (ignored).
