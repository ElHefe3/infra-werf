# D074 — Native suites have drifted from the interface since T066

Date: 2026-12-02. State: resolved (the owner chose to update the suites now; all 19 pass). Affected tickets: T070, T066. Related: [D073](D073-safety-rule-inventory.md).

## Finding

T070 asks that all existing native suites pass unchanged. Running the 19 suites against a release build of revision 3ab51ee (plus one uncommitted fix, below) on 2026-12-02 gave 13 passes and 6 failures.

Every failure is a test that looks for something the interface no longer shows in that form. The interface changed in T066 (Settings pages, compact plugin screens, 2026-11-19) and S14 (app tiles, 2026-11-18); the suites were not all updated. T066 has no acceptance evidence. None of the failures is caused by the policy, trust level, layered settings or sync work; the one clash that work did cause is fixed (below).

| Suite | Result | Cause |
| --- | --- | --- |
| desktop | pass, after test edit | Opens the collapsed "What it asks for" and "Recent activity" sections and the Plugin activity Settings page first |
| ssh, health, inventory, files, terminal, elevation, workloads, workload-control, monitoring, packs | pass | |
| plugin-views, plugin-backups | pass | Page policy and plugin backups still hold |
| file-changes | fail | Folder-disconnect scenario: the file list is still shown |
| apps | fail | Two app tiles match a case-insensitive text filter ("Fixture Dashboard" and "Fixture dashboard") |
| pack-map | fail | App tiles no longer show the address line the test expects |
| plugin-install | fail | Looks inside the collapsed "About and installation" section |
| plugin-update | fail | Needs the Plugin activity Settings page opened first |
| plugin-jobs | fail | Looks inside the collapsed "Actions it may ask for" section |

## What the T070 to T074 work caused

The new sync line in Preferences and in the top bar first carried `role="status"`, and the desktop suite finds the action message by that role, so two elements matched. The role was removed from both lines; a live status that never announces anything did not need it.

The desktop suite was updated for T066 (three edits in `scripts/verify_desktop.mjs`), which is why it now passes.

## Resolution

The owner chose to update the suites now. Six suites had their interface lookups updated (commit 8375ee3): collapsed sections are opened first, the Plugin activity page is opened for the log, app tiles match case-sensitively and show their address behind the Details button, the edge label class is `.edge-label`, and the file-changes map comparison ignores an SSH-config candidate for the alias the test briefly used. All 19 suites then passed and T070 closed ([evidence](../evidence/T070-acceptance.md)).

## Setup notes

The suites need a release build with the frontend built first (`pnpm tauri build --no-bundle`) and the Linux test container (`localhost/atlas-linux-fixture:20261026`, built from `scripts/fixtures/linux/Containerfile`, which downloads `node:24-bookworm` and OpenSSH packages). The Podman machine must be running. The suites use their own databases under `.tools`.
