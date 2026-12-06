# T078 acceptance — security updates across every server

Date: 2026-12-06. Feature: F35 / S21. Ticket: T078.
Revision: pending
Result: pending T057 and the owner's review

InfraWerf branch `feature/s13-api-v3`; the Updates plugin on branch `api-v3` of `infrawerf-plugins` (commit cbedd23). Nothing of this is installed.

## What changed

- **InfraWerf** (plugin API v3, unreleased): a job's result may carry a one-line `summary`, shown with the job in the Findings view. An entry and its card mark say "stale" when the latest run is older than the job's schedule plus five minutes, or, without a schedule, older than 15 minutes.
- **The Updates plugin 1.1.0**: security fixes waiting and a due reboot are findings, so they mark the server's card and list it first in Findings. Every run sets a summary such as "5 pending · 0 security fixes · 16 vulnerable · reboot due". The overview is the Findings view from T057, which lists only servers where the owner allows the job right now.

## Criteria

- **A server with security updates is marked on the map and in its job, and the schedule keeps running.**
  - Harness (8 tests, against this InfraWerf's sandbox and extractor): a pending openssl fix gives the finding "1 security fix waiting"; host4's captured output gives "Reboot due: running 7.2.14-arch1-1, which is no longer installed".
  - The marking, the job list and the schedule are T057's, proven by the native `plugin-backups` suite with the reference plugin.
- **The overview lists every allowed server and no other, and marks stale counts.**
  - Allowed servers only: T057's `plugin-backups` suite (withdrawing the plugin on one server removes it).
  - Summary line: `plugin-backups` shows "3 backups checked, 2 failing" for each server and both are fresh.
  - Stale: core test `a_summary_is_read_from_v3_and_results_go_stale_with_the_schedule` (every 360 minutes: fresh at 300, stale at 366; no schedule: stale after 15).

## Open

- **Not run on the owner's servers.** The Updates plugin needs Arch's `checkupdates` and `arch-audit`, which the Linux fixture (Debian) does not have, so no native suite runs it. It needs an InfraWerf with plugin API v3 installed, then a run on the lab.
- **Owner review** of the overview, with T057's.
