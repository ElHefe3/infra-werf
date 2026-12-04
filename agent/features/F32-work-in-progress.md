# F32 — Work in progress and closing while busy

<!-- atlas-feature: {"id":"F32","scope":"S18","depends_on":["F12"],"deferred":false} -->

## Work packet

**Outcome:** The owner can see when InfraWerf is working, and closing it while it works asks what to do instead of refusing.

**User journey:** Notice the quiet "working" mark in the top bar → hover it to see what runs → close the window while a check runs → choose to keep it open, close when finished, or stop the work and close.

**Scope:** [S18](../scopes/S18-work-in-progress.md). **Feature prerequisites:** [F12](F12-release-acceptance.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation.

Context: requested by the owner on 2026-12-03 during the S16 review, when closing was refused with an error banner. Placed in its own scope because adding it to F27 would reopen S14, on which S17 depends.

## T075 — Work in progress and closing while busy

<!-- atlas-ticket: {"id":"T075","feature":"F32","status":"done","depends_on":["T026"],"evidence":"../evidence/T075-acceptance.md"} -->

**Pillars:** P4, P1, P2

### Outcome and included work

A small indicator in the top bar shows when InfraWerf is working (a background check, a plugin job, a save), with what it is doing on hover or click, without drawing attention. Closing while work is running opens a dialog instead of an error banner: it says what is running and offers **Keep InfraWerf open**, **Close when finished**, and **Stop the work and close**. Requested by the owner on 2026-12-03 after closing was refused with "InfraWerf is finishing a local operation or has an open SSH session".

### Exclusions

Undoing actions already carried out on a server; changing what the background checks do or how often.

### Implementation and contracts

Every workspace operation carries a kind (a change on this PC, a reachability check, live monitoring of a server, reading the SSH configuration, a plugin job, a file transfer). A command reports the running work by kind. Closing while work runs keeps the window open and asks; *Close when finished* starts no new background work and closes as soon as nothing runs; *Stop the work and close* also cancels what can be cancelled and discards partial results (a check or job stopped part-way saves nothing, an unsaved file edit is discarded). Something already sent to a server cannot be undone and the dialog says so. Cancelling either choice before it closes returns to normal.

**Ticket dependencies:** [T026](F12-release-acceptance.md).

### Acceptance criteria

- [x] While work runs, the top bar shows a quiet indicator naming what is running; it disappears when idle.
- [x] Closing while work runs opens the dialog with the three choices and clear wording, and no error banner.
- [x] *Close when finished* closes by itself once idle and starts no new background work meanwhile.
- [x] *Stop the work and close* cancels running checks and jobs, saves no partial results, and closes.
- [x] Keeping InfraWerf open, or cancelling a pending close, returns to normal background work.

### Verification

Rust tests for the work register and the close modes; UI model tests for the indicator and dialog text; a native journey that closes during a slow check; owner review on the installed build.

### Evidence and closure

Built 2026-12-03: `crates/atlas-core/src/work.rs` (the work register: kinds, close modes, 5 tests) replaces the bare operation count; every operation is admitted under a kind, and work nested in a background check counts as that check (`WorkScope`). Commands `work_state` and `close_choose`; the tick sends `atlas-work-changed` when running work changes and closes the window once a pending close is due; a refused close emits `atlas-close-asked` instead of the old banner. Stopping cancels health checks, broker operations (`OperationBroker::cancel_all`), plugin jobs, tunnels and file sessions, and a live check stopped part-way saves no observation. Fixed on the way: a refused close used to cancel every health check until restart. UI: `ui/work-model.ts` (4 tests), `ui/work.tsx` (top-bar indicator after 0.8 s of work, close dialog). Workspace test `closing_while_busy_asks_and_honours_the_owners_choice`. The native SSH journey now closes during a slow check and checks the dialog, keep open, a called-back close, and stop-and-close. The full native suite (21 steps) passed on the 0.1.17 release binary on 2026-12-03, over several runs: `ssh` and `files` were updated for the dialog, and `file-changes`, `plugin-views` and `settings` each failed once on timing and passed on rerun. Installed 0.1.17 on the owner's workspace the same day ([owner checklist](../evidence/S18-owner-checklist.md)). Checked on the owner's installed 0.1.17 through the debug port on 2026-12-03 (owner away, with their go-ahead): the dialog appeared during a live check with the three choices, Keep open returned to normal, and Close when finished closed InfraWerf once the check ended. It also showed one live check reported as "Checking 3 servers over SSH": steps inside a check were counted as more checks. Fixed in 0.1.18 (steps inside a check or job are counted for closing but not shown; requests are not counted), with a test in work.rs; the full native suite passed on the 0.1.18 release binary (plugin-views failed once at its view-text check, as on 0.1.17, and passed on rerun). Installer InfraWerf_0.1.18_x64-setup.exe SHA-256 $h. Installed on the owner's workspace the same day after a backup ([owner checklist](../evidence/S18-owner-checklist.md)). On 2026-12-03 the full native suite passed in one unbroken run (21 steps) on the release binary of `512cdfd` (the plugin-views journey no longer mistakes a closing view for the next one), and Close when finished was pressed on the owner's workspace through Windows UI Automation while a check ran: InfraWerf closed by itself when it ended. The owner accepted it on the installed 0.1.18 build on 2026-12-04 ([T075-acceptance](../evidence/T075-acceptance.md)).

### Stop conditions

Stop if stopping work could leave the workspace database or a file on a server half-written.
