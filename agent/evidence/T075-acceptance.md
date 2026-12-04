# T075 acceptance — work in progress and closing while busy

Date: 2026-12-04. Feature: F32 / S18. Ticket: T075.
Revision: 6fae567
Result: pass

Branch `docs/pillars`; nothing pushed. The owner tested the installed 0.1.18 build on their own workspace with the [S18 owner checklist](S18-owner-checklist.md), ticked every box and accepted it with no wording changes. The workspace was backed up before each install (0.1.17 and 0.1.18).

## Criteria

- **While work runs, the top bar shows a quiet indicator naming what is running; it disappears when idle.** `ui/work.tsx` (shown after 0.8 s of work, gone 0.4 s after) and `ui/work-model.ts` (4 tests). Owner: the Working mark appears now and then, says what runs on hover, does not flicker or draw attention. A miscount found on 0.1.17 ("Checking 3 servers over SSH" for one check) was fixed in 0.1.18 (`b3ab4d1`, test in `work.rs`).
- **Closing while work runs opens the dialog with the three choices and clear wording, and no error banner.** `atlas-close-asked` replaces the old banner; the native SSH and Files journeys close during work and check the dialog. Owner: confirmed, wording reads clearly.
- **Close when finished closes by itself once idle and starts no new background work meanwhile.** `WorkRegister` admits only the owner's requests while a close waits (`work.rs` tests, workspace test `closing_while_busy_asks_and_honours_the_owners_choice`); the SSH journey calls a pending close back with Don't close. Owner: confirmed; also seen on the owner's workspace on 2026-12-03, pressed through Windows UI Automation during a live check.
- **Stop the work and close cancels running checks and jobs, saves no partial results, and closes.** Stopping cancels health checks, broker operations, plugin jobs, tunnels and file sessions, and a live check stopped part-way saves nothing; the SSH journey stops a slow check and finds the database unchanged and the app exited. Owner: closes within a few seconds.
- **Keeping InfraWerf open, or cancelling a pending close, returns to normal background work.** Register and workspace tests (a refused close leaves background work running; cancelling restores it); the journeys check Keep open and Don't close. Also fixed: a refused close used to cancel every health check until restart.

## Checks

All Rust tests (230) and 63 UI tests pass; the full native suite (21 steps) passed in one unbroken run on the release binary of `512cdfd`.
