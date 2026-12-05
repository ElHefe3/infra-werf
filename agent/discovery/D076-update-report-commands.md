# D076 — What a server can report about updates and CVEs without sudo

Date: 2026-12-05. State: open; the owner's servers are not checked yet. Affected tickets: T076, T077. Related: [F33](../features/F33-update-cve-report.md), [packs](../../docs/plugin-api/packs.md).

## Why this matters

The owner's five servers all run Arch Linux on x86-64 with systemd (`homelab/ops/agent-access.md`). So Arch comes first, not Debian as F33 first assumed. Debian is recorded too, for the test fixture and for other owners.

## How this was tested

Every command was tested in a throwaway Podman container on this PC, run as an ordinary user with no sudo:

- **Arch:** `archlinux:latest`. Root first synced the package databases and installed the tools, as a server's own maintenance would.
- **Debian 12:** the test fixture image `atlas-linux-fixture:20261026`. Root first refreshed the apt lists, as Debian's `apt-daily.timer` does.

No command was run on the owner's servers. The containers reached the distributions' own mirrors and security trackers.

The test `update_report_commands_pass_the_program_rule` in `crates/atlas-core/tests/plugin_manifest.rs` shows that every command below, written exactly as here, passes the manifest rules.

## Arch Linux

| Fact | Command (no sudo) | Needs installed | Freshness | Seen in the test |
| --- | --- | --- | --- | --- |
| Pending updates | `checkupdates` | `pacman-contrib`, `fakeroot` | Current: syncs a private copy of the package databases in `/tmp/checkup-db-<uid>` | 86 lines of `name old -> new`; exit 0. Without `fakeroot` it fails with "Cannot find the fakeroot binary". |
| Pending updates, no network | `checkupdates --nosync` | as above | As of the last `checkupdates` run by that user | Same 86 lines |
| Pending updates, system databases | `pacman -Qu` | nothing | As of root's last `pacman -Sy` | 86 lines; stale unless root syncs |
| Known vulnerable packages, with CVEs | `arch-audit --json` | `arch-audit` | Fetches the whole tracker list from security.archlinux.org on each run | JSON list of advisories: packages, severity (High/Medium/…), type, fixed version or null, CVE IDs |
| Security updates (a fix is in the repos) | `arch-audit --json --upgradable` | `arch-audit` | as above | `[]` in the test: every open advisory had no fixed version yet |
| Reboot needed | `uname -r` and `ls /usr/lib/modules` | nothing | Current | Not testable in a container (it runs the host's kernel). On Arch the running kernel's modules folder disappears after a kernel upgrade, so a missing `uname -r` entry means a reboot is due. |
| Container images in use | `podman ps --format json`, `docker ps --format json` | the engine | Current | Image name and ID per container; nothing about newer images |

### Arch points to decide

- **Arch has no security flag on updates.** "Security update" can only mean a pending update that `arch-audit --upgradable` lists. Severity comes from the Arch security tracker.
- **`checkupdates` is a Bash script.** It runs `fakeroot pacman` on a private database copy. The program rule checks only the program name, so it passes. Inside, though, it is a wrapper that runs other programs and writes under `/tmp`, which is a judgement for the owner. The alternative, `pacman -Qu`, is only as fresh as root's last sync. And running `pacman -Sy` on a timer without upgrading invites partial upgrades, which Arch advises against.
- **Network from the server.** `checkupdates` contacts the configured mirrors, and `arch-audit` downloads the whole advisory list. Neither sends which packages are installed. InfraWerf itself sends nothing.
- **Services needing a restart after an update.** No standard Arch tool reports this without root, so it is a gap. Only the kernel reboot is covered.

## Debian and Ubuntu

| Fact | Command (no sudo) | Needs installed | Freshness | Seen in the test |
| --- | --- | --- | --- | --- |
| Pending updates | `apt-get -s upgrade` | nothing | As of the last `apt-get update` (`apt-daily.timer`) | 87 `Inst` lines |
| Security updates | same command, lines whose source is `Debian-Security` / `-security` | nothing | as above | 79 of the 87 |
| Pending updates (human form) | `apt list --upgradable` | nothing | as above | Same counts, but it warns that apt has no stable command-line interface. Prefer `apt-get -s`. |
| Fixed CVEs | `debsecan --suite bookworm --only-fixed --format summary` | `debsecan` | Downloads the tracker data from security-tracker.debian.org on each run | 5,558 lines on the old fixture image: past the 64 KiB output limit, so a run ends with "output limit" |
| Reboot needed | `cat /var/run/reboot-required.pkgs` | `update-notifier-common` or `unattended-upgrades` (default on Ubuntu, not on Debian) | Current | File absent on the fixture |

### Debian points to decide

- `debsecan` needs the release codename as an argument. A pack argv is fixed, so a plugin would need one command per release, or a new parameter source.
- On a neglected server, `debsecan` output can exceed the output limit. Counting security updates from `apt-get -s upgrade` stays small.

## Refused as written

These are refused, and the forms in the tables avoid them:

| Command | Refused with |
| --- | --- |
| `apk version -l '<'` (Alpine) | `unsafe_argument` |
| `arch-audit --format "%n\|%s"` | `unsafe_argument` |
| `docker ps --format '{{.Image}}'` | `undeclared_parameter` |

## Still open

1. **Are the tools installed on the owner's servers?** A read-only check of `pacman -Q pacman-contrib fakeroot arch-audit`, `uname -r` and `ls /usr/lib/modules` on each server needs the owner's go-ahead. If the tools are missing, the owner chooses whether to install them; InfraWerf will not.
2. **`checkupdates` or `pacman -Qu`** for pending updates on Arch.
3. **Restart-needed services** stay a gap unless the owner accepts root-only tools later (S20).
