# T077 acceptance — the Updates plugin, report-only

Date: 2026-12-05. Feature: F33 / S19. Ticket: T077.
Revision: 139215c
Result: pass

InfraWerf branch `docs/update-cve-scope`. The plugin is `homelab/infrawerf-updates` at revision 306b237, built as `dist/infrawerf-updates-1.0.0.zip` (SHA-256 `48e071315c2d884774652845d57fa622aa416471f3409660afee2475284c1ab1`). Nothing is pushed.

The plugin ran on the installed InfraWerf 0.1.18 in the owner's own workspace. The agent read the screens through the WebView debugging port; it entered no PIN.

## Criteria

- **The plugin installs from its repository with the read-only trust level and runs on the owner's servers.**
  - The owner installed it from the archive at 17:41 and allowed read saved state, SSH and read-only commands on all seven servers at 17:42.
  - The owner first chose Trusted automation. At the owner's request at 20:19, the agent revoked it, disabled the plugin and enabled it again as **Read-only**. The plugin page shows "Enabled · Read-only", and the server permissions were kept.
  - The owner set "Check for updates" to run every 360 minutes on every server.
  - At 20:28, at the owner's go-ahead, the agent pressed Run on lab-server-4. The job finished in under a second: 5 pending updates, 16 known vulnerable packages with 0 fixable, and a reboot due (running 7.2.14-arch1-1, no longer installed). This matches the harness's captured lab04 case.
- **The Updates tab shows pending updates, security fixes, known vulnerable packages and whether a reboot is due, each with when it was read.**
  - lab-server-4's Updates tab reads "Updates on lab-server-4", "Checked just now · every 6 h", then four counts: 5 pending, 0 security fixes, 16 known vulnerable packages ("0 critical, 2 high"), reboot due "Yes".
- **The view tab lists pending packages, the security ones, and the CVEs with severity where known.**
  - The vulnerable table lists 16 packages with severity and CVEs, High first (libxml2, pam). The pending table lists archlinux-keyring, flex, nodejs, tailscale and xz with installed and available versions. None is a security fix, matching arch-audit.
  - The view showed no hint or error.
- **Every command the plugin runs is visible on its plugin page and in Plugin activity.**
  - The plugin page ("What it adds") and the server's Plugin data tab list all six commands with their exact command lines.
  - Plugin activity logged the 20:28 run step by step: for each of `security-fixes`, `advisories`, `pending-updates`, `running-kernel` and `installed-kernels`, "Asked to use ssh_session: Allowed", "Asked to use run_approved_command: Allowed" and "Ran its command: Finished", then "Ran its job "check-updates": done". `pending-local` did not run because `checkupdates` succeeded.
- **API gaps found while building it are filed as tickets.**
  - T082 (`ok_exit_codes`) and T083 (`suggested_every_minutes`). Marking the server's card waits for T057, through T078.

## Notes

- **Verification differs from the plan.** The packet asks for a native suite against a fixture server. Instead, the plugin's harness runs the built `job.wasm` in InfraWerf's own sandbox against real lab04 output (8 tests), and the job then ran on the real lab-server-4 with the same result. No fixture server was built.
- **One entry "Its view tried something not allowed"** at 20:25 counts a request to the view's server from outside the view. InfraWerf does not charge these to the plugin, and the plugin made no refused request.
- **Not yet run on the other servers.** Their first scheduled run is at about 02:26 on 2026-12-06. lab-server-2 has a full root disk and an unfinished upgrade; lab-server-1 is unreachable; git-host and spare-pc may not have the tools. Those runs are expected to report what they could not read.
- **Owner review of the Updates tab** belongs to the S19 gate.
