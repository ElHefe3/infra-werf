# S18 — Owner checklist for work in progress and closing (T075)

The owner ran this on the installed 0.1.18 on 2026-12-04 and ticked every box. The results are in `T075-acceptance.md` and `S18-acceptance.md`.

**Build:** InfraWerf 0.1.18, `target\release\bundle\nsis\InfraWerf_0.1.18_x64-setup.exe`, built 2026-12-03 from `b3ab4d1`. Installer SHA-256 `DF7C99B4424A9E712F9EFC17E84136C449E558934CA64177F84AF85725410F1E`. The full native suite (21 steps) passed on the release binary of this code; `plugin-views` failed once at its view-text check and passed on rerun. 0.1.17 was installed first; checking it on your workspace found one live check shown as "Checking 3 servers over SSH", fixed in 0.1.18.
**Installed:** 2026-12-03, silent install, registry shows 0.1.18; installed `atlas-native.exe` SHA-256 `935DC5F744D47E4DD5F776CCA63C26664A12E9A3D2395C914119BA78F608BE16`.
**Workspace:** your own, backed up first to `%APPDATA%\dev.atlas.workspace\pre-0.1.18-install-20261203-200315` (with `SHA256SUMS`; copies match the originals).

## T075

- [x] With your monitored servers, a small **Working** mark appears now and then in the top bar, next to the look buttons. Hovering it says what runs (for example "Checking a server over SSH"). It does not flicker and does not draw attention.
- [x] Close InfraWerf while the mark shows (or with a Files session open): a dialog **InfraWerf is still working** lists what runs and offers **Keep InfraWerf open**, **Close when finished** and **Stop the work and close**. No red banner.
- [x] **Keep InfraWerf open**: the dialog goes and everything carries on.
- [x] **Close when finished**: the dialog says it will close by itself, with **Don't close**; InfraWerf closes by itself once the work is done.
- [x] **Stop the work and close**: InfraWerf closes within a few seconds.
- [x] The wording reads clearly to you; note anything to change.

## Reply

Tell me which boxes passed and any wording to change.
