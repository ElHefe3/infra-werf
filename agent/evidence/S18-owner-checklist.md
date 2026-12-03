# S18 — Owner checklist for work in progress and closing (T075)

Not evidence yet: this is what the owner runs. The results become `T075-acceptance.md` and `S18-acceptance.md`.

**Build:** InfraWerf 0.1.17, `target\release\bundle\nsis\InfraWerf_0.1.17_x64-setup.exe`, built 2026-12-03 from `239b7fe`. Installer SHA-256 `46488A90DB9BBBF8FF687EB94CA164D55ED388E1788A19C733AE6BC22203608C`. The full native suite (21 steps) passed on the release binary of this code, over several runs: `ssh` and `files` were updated for the close dialog; `file-changes`, `plugin-views` and `settings` each failed once on timing and passed on rerun (in the `settings` failure the screen showed the right values just after the check gave up).
**Installed:** 2026-12-03, silent install, registry shows 0.1.17; installed `atlas-native.exe` SHA-256 `6FAE1F2A81DE2FF4FAA705B00EC55898DFD98CEF6F66BB5174C108BC3FAB1D09`.
**Workspace:** your own, backed up first to `%APPDATA%\dev.atlas.workspace\pre-0.1.17-install-20261203-161818` (with `SHA256SUMS`; copies match the originals).

## T075

- [ ] With your monitored servers, a small **Working** mark appears now and then in the top bar, next to the look buttons. Hovering it says what runs (for example "Checking a server over SSH"). It does not flicker and does not draw attention.
- [ ] Close InfraWerf while the mark shows (or with a Files session open): a dialog **InfraWerf is still working** lists what runs and offers **Keep InfraWerf open**, **Close when finished** and **Stop the work and close**. No red banner.
- [ ] **Keep InfraWerf open**: the dialog goes and everything carries on.
- [ ] **Close when finished**: the dialog says it will close by itself, with **Don't close**; InfraWerf closes by itself once the work is done.
- [ ] **Stop the work and close**: InfraWerf closes within a few seconds.
- [ ] The wording reads clearly to you; note anything to change.

## Reply

Tell me which boxes passed and any wording to change.
