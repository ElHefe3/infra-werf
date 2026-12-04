# S16 — Owner checklist for layered settings and sync (T073, T074)

The owner ran this on 2026-12-03 and ticked every box. The results are in `T073-acceptance.md`, `T074-acceptance.md` and `S16-acceptance.md`. F29 (T070, T071) is already accepted.

**Build:** InfraWerf 0.1.16, `target\release\bundle\nsis\InfraWerf_0.1.16_x64-setup.exe`, built 2026-12-03 from `1a8b8ac` plus the version bump. Installer SHA-256 `C013BE0010C9488F324A807F9410B51E8FF75D6A27E15DAE1DD735A7EFE9E42A`. The full native suite (21 steps, including the new `settings` step) passed on the release binary of this code: every step passed, over three runs, because two steps (plugin-jobs, safety) first timed out taking a screenshot and passed on rerun. `safety` and `settings` passed again on the 0.1.16 binary itself, and the settings step confirmed it has no stand-in server.
**Installed:** 2026-12-03, silent install, registry shows 0.1.16; installed `atlas-native.exe` SHA-256 `69FED8B2E6E5F7FFAA5E3E40E4CCC8378A01BF30F2831B49DE21DA04FFEB1A7A`.
**Workspace:** your own, backed up first to `%APPDATA%\dev.atlas.workspace\pre-0.1.16-install-20261203-134343` (`atlas.sqlite3`, its journal, `pin.json`, with `SHA256SUMS`; copies match the originals).

**Leaves something behind:** no server exists yet, so any workspace change you make here stays queued as "Not yet shared" on the map indefinitely; removing a workspace value queues another change. When you are done I can put the settings and queue tables back from the backup, so the mark disappears, or you keep them. Your own values (not workspace) are never queued.

## T073 — Settings → General → Preferences

- [x] Each setting shows its value and where it comes from ("Built-in default").
- [x] Change "Activity entries per page" (type a number, then click elsewhere): it shows "Your own choice". **Use the default** brings back 100 and "Built-in default".
- [x] Set your own value again, tick **Lock it**, press **Set … for the workspace**. If InfraWerf is locked it asks for the PIN. Afterwards it reads "Workspace value: …, locked", the source is "Set by the workspace (locked)", and the number cannot be edited.
- [x] Quit and reopen: the values and sources are the same.
- [x] **Remove workspace value**: your own value answers again ("Your own choice").

## T074 — Not yet shared, and the contract

- [x] After the workspace change above, the map's top bar shows **Not yet shared (n)** and Preferences says "Not yet shared: n changes waiting for a server". After a restart it is still there.
- [x] The other states need a server, which does not exist yet. They are shown by the native journey against the in-memory stand-in (switched off, on, refusing, holding a newer value). Look at the screenshots `not-yet-shared.png` and `replaced.png` in `.tools\native-settings-proof-696a1652-a02e-4bed-bc9f-073614fc703a` and say whether the wording reads right: "Server offline (n)", "Shared", "Out of sync", "the server refused it (…)", "the server's value won (revision n); your value was replaced", with a Dismiss button.
- [x] Read [SYNC-CONTRACT.md](../SYNC-CONTRACT.md) (two pages). It now includes the base revision. Accept it as the contract the future server must speak, or note what to change.

## Reply

Tell me which boxes passed, anything that looked wrong, and whether to put the settings tables back from the backup. When all pass I close T073 and T074, then S16, which also lets T072 (the Safety page) close.

**Recheck:** the first ticks were made in a run without the Preferences section; the workspace-value steps were redone and checked on 2026-12-03, recorded in [T073-acceptance](T073-acceptance.md#recheck-2026-12-03).
