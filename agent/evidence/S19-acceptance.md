# S19 acceptance — updates and CVEs, reported by a plugin

Date: 2026-12-05. Scope: S19. Feature: F33. Tickets: T076, T077.
Revision: d24d165
Result: pass

Branch `docs/update-cve-scope`; nothing pushed. The plugin is `homelab/infrawerf-updates` at 306b237, also local.

## Tickets

| Ticket | Evidence |
| --- | --- |
| T076 what a server can report without sudo | [T076-acceptance](T076-acceptance.md) |
| T077 the Updates plugin, report-only | [T077-acceptance](T077-acceptance.md) |

## Gate

| Gate item | Result |
| --- | --- |
| The plugin needs only the read-only trust level, and runs nothing that is not shown on its plugin page and in Plugin activity. | Pass: it runs enabled as Read-only on the installed 0.1.18 build. Its six commands are listed on its plugin page and in the Plugin data tab, and Plugin activity logged each command of the lab-server-4 run (T077). |
| Counts and CVEs come from the servers' own tools; InfraWerf sends nothing outside the network. | Pass: the counts come from `checkupdates`, `pacman`, `arch-audit`, `uname` and `ls` on the server, through the owner's SSH access. `checkupdates` and `arch-audit` contact the server's mirrors and security.archlinux.org from the server itself, as the plugin's README states; InfraWerf and the plugin make no outside request. |
| Counts show when they were read. | Pass: the Updates tab shows "Checked just now · every 6 h" above the counts. |
| The owner accepts the Updates tab on the installed build. | Pass: the owner accepted lab-server-4's Updates tab on 2026-12-05. Badges on the server's card moved to S21 (T078) on the same day. |

## Left for later

- The other servers' first scheduled run is at about 02:26 on 2026-12-06. lab-server-2 must be repaired first (full root disk, unfinished upgrade).
- Debian and Ubuntu commands are in D076 but not in the plugin.
- API gaps T082 and T083 are deferred under S13.
