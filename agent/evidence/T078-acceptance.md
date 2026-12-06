# T078 acceptance — security updates across every server

Date: 2026-12-06. Feature: F35 / S21. Ticket: T078.
Revision: pending
Result: pending T057 and the owner's review

InfraWerf branch `feature/s13-api-v3`; the Updates plugin on branch `api-v3` of `infrawerf-plugins` (commits cbedd23 for findings, 7e2f007 and 778c049 for Debian and Ubuntu). Nothing of this is installed on the owner's workspace.

## What changed

- **InfraWerf** (plugin API v3, unreleased): a job's result may carry a one-line `summary`, shown with the job in the Findings view. An entry and its card mark say "stale" when the latest run is older than the job's schedule plus five minutes, or, without a schedule, older than 15 minutes.
- **The Updates plugin 1.1.0**: security fixes waiting and a due reboot are findings, so they mark the server's card and list it first in Findings. Every run sets a summary such as "5 pending · 0 security fixes · 16 vulnerable · reboot due". The overview is the Findings view from T057, which lists only servers where the owner allows the job right now.

## Criteria

- **A server with security updates is marked on the map and in its job, and the schedule keeps running.**
  - Harness (8 tests, against this InfraWerf's sandbox and extractor): a pending openssl fix gives the finding "1 security fix waiting"; host4's captured output gives "Reboot due: running 7.2.14-arch1-1, which is no longer installed".
  - The marking, the job list and the schedule are T057's, proven by the native `plugin-backups` suite with the reference plugin.
  - **End to end on Debian 12** (one-off proof, `.tools/proof_updates_debian.mjs`, not a committed suite): the Updates plugin was installed from its folder into a release InfraWerf with its own database, Read-only, and its job ran over real SSH as the ordinary user `fixture` in the Linux test container, after root refreshed apt's lists. It read 87 pending updates, 79 from `-security`, and reported "79 security fixes waiting" as a finding with the summary "87 pending · 79 security fixes · vulnerable not read · no reboot due"; the Findings view listed the server, not stale. After root created `/run/reboot-required`, the next run added "Reboot due: running 6.6.87.2-microsoft-standard-WSL2; the server asks for a reboot".
- **The overview lists every allowed server and no other, and marks stale counts.**
  - Allowed servers only: T057's `plugin-backups` suite (withdrawing the plugin on one server removes it).
  - Summary line: `plugin-backups` shows "3 backups checked, 2 failing" for each server and both are fresh.
  - Stale: core test `a_summary_is_read_from_v3_and_results_go_stale_with_the_schedule` (every 360 minutes: fresh at 300, stale at 366; no schedule: stale after 15).

## Open

- **Not run on the owner's servers.** The Arch path is covered by the harness with host4's captured output; the Debian path ran end to end in the test container. Both need an InfraWerf with plugin API v3 installed, then a run on the lab.
- **Owner review** of the overview, with T057's.
