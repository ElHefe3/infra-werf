# T076 acceptance — what a server can report without sudo

Date: 2026-12-05. Feature: F33 / S19. Ticket: T076.
Revision: 0fe0658
Result: pass

Branch `docs/update-cve-scope`; nothing pushed. Findings are in [D076](../discovery/D076-update-report-commands.md).

## Criteria

- **A discovery note lists each command, the facts it reports, whether it needs root, and how fresh its data is.**
  - D076 has a table for Arch and one for Debian, built from runs as an ordinary user in throwaway containers.
  - On the owner's servers, after the owner installed `arch-audit`, `pacman-contrib` and `fakeroot` on host2–host5 on 2026-12-05, the commands were run without sudo on host3, host4 and host5:
    - `checkupdates` reported 3, 4 and 0 pending updates.
    - `arch-audit` reported 13, 16 and 10 open advisories, none with a fix in the repositories yet.
    - `arch-audit --json` output was 2.6–4.1 KB, well under the 64 KiB output limit.
- **Every listed command passes the manifest rules.**
  - The test `update_report_commands_pass_the_program_rule` (`crates/atlas-core/tests/plugin_manifest.rs`) passes; all 13 manifest tests pass.
- **Gaps are named in the note.**
  - Arch has no security label on updates; `arch-audit --upgradable` stands in for one.
  - No tool reports services that need a restart without root.
  - `debsecan` needs the release name, and its output can exceed the limit.
  - The `reboot-required` file is missing on plain Debian.
  - `checkupdates` is a Bash script that passes the program rule by name only.

## Decisions

- **Pending updates on Arch use `checkupdates`.** Proposed on 2026-12-05, and the owner did not object.
- **The owner installed the tools themself,** using `homelab/ops/tools/install-update-tools.ps1`.

## Not covered

- host1 was unreachable.
- host2's upgrade failed with a full root disk, so the report commands were not run there (see D076).
