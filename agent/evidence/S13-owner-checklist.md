# S13 and S21 — Owner checklist for plugin API v3

For the owner, when back at the PC. Nothing here has been installed yet.

**Build:** InfraWerf 0.1.19, `target\release\bundle\nsis\InfraWerf_0.1.19_x64-setup.exe`, built 2026-12-06 from `750e4ef` on branch `feature/s13-api-v3`. Installer SHA-256 `3c6dbec3089b55614cd1e39952258052b2922a2c51472a0ec50765acff1695ef`. Every native suite except `settings` (which needs the stand-in build) passed on release binaries of this branch on 2026-12-06; the `desktop` suite passed on this exact binary.
**Plugins** (branch `api-v3` of `infrawerf-plugins`, not pushed):

- Updates 1.1.0, `updates\dist\infrawerf-updates-1.1.0.zip`, SHA-256 `cf9c9386c267771558f2aad254b64b165dc96f3a5ab98840c103112b6a360ec2`.
- Server health 1.0.0, `health\dist\infrawerf-health-1.0.0.zip`, SHA-256 `7df2b20ab17a857e5f7d51e831b18bf865e322d47b993b75b62eed6baac8b79b`.

**Before installing:** back up `%APPDATA%\dev.atlas.workspace`. Plugins written for v1 and v2 keep working; Updates 1.0.0 stays as it is until you update it.

## Decisions

- [ ] **D078 (T054):** may `* ? [ ]` in pack arguments be used with any allowed program, or only with a list such as `systemctl` and `journalctl`? The reasoning is in `agent/discovery/D078-pack-argument-patterns.md`.

## T057 and T078 — Findings across servers

- [ ] After installing, update the Updates plugin to 1.1.0 from its zip (it asks you to review the new commands: `cat /etc/os-release`, `apt list --upgradable`, `ls /run/reboot-required`). Enable it again Read-only.
- [ ] Under **Check for updates** in a server's Plugin data tab, **Turn on every 360 minutes** is offered and nothing runs until you press it.
- [ ] After a run, a server with security fixes or a due reboot shows **⚑ Check for updates: N need attention** on its card (the text may be cut off on a narrow card; its tooltip has the reasons).
- [ ] **Findings** in the main menu (Operations) lists every server where the plugin is allowed, findings first, each with its summary line ("5 pending · 0 security fixes · 16 vulnerable · reboot due") and **Open**, which goes to that server's Plugin data tab.
- [ ] A server whose last run is older than its schedule says **Stale**.
- [ ] The overview and the wording read clearly to you; note anything to change.

## Server health (new plugin, optional)

- [ ] Install `infrawerf-health-1.0.0.zip`, read its six commands, enable it Read-only and allow it on your servers.
- [ ] Its findings match what you know: host2's full root disk should show as "/ is NN% full".

## Reply

Tell me which boxes passed, your D078 decision, and any wording to change.
