# S22 progress — the plugin store

Date: 2026-12-06. Scope: S22. Feature: F36. Tickets: T084, T085, T086.
Revision: pending
Result: pending the owner's key, the public repository, the first signed release and the owner's review

InfraWerf branch `feature/s13-api-v3`; the catalog tools on branch `api-v3` of `infrawerf-plugins`. Nothing is installed on the owner's workspace and no real catalog was contacted. The owner's decisions are in [D077](../discovery/D077-plugin-store.md).

## Built

- **T084 (infrawerf-plugins):** `scripts/catalog.py` builds `catalog/index.json` from each plugin's signed archive and checks a signed catalog against the archives; `scripts/minisign.py` verifies minisign signatures in plain Python; `catalog/README.md` gives the owner's key and release steps. The Updates harness's real host4 output is replaced by a made-up Arch sample before the repository goes public.
- **T085 (InfraWerf):** `atlas_core::catalog` reads and checks catalogs (format 1, [docs/plugin-api/catalog.md](../../docs/plugin-api/catalog.md)); Settings → Plugin store lists each catalog's plugins with what they ask for and run before anything is downloaded; install is today's install from an address with the entry's SHA-256 and the catalog's key, plus a check that the manifest is the one listed. The first-party catalog and key are built in (D077-2); `FIRST_PARTY_KEY` stays empty until the owner creates the key. A plugin from a catalog the owner added is enabled Read-only only, the first time (D077-4), enforced in `plugin_enable`.
- **T086 (InfraWerf):** Check for updates fetches every catalog and marks newer versions; Check update goes through T046's reviewed update and is refused (`different_signer`) unless the installed version was verified with the catalog's key. A schedule (every 6 hours, day or week) is off by default (D077-3); a scheduled check only fetches, and each fetch is logged as scheduled.

## Checks

| Check | Result |
| --- | --- |
| `cargo test -p atlas-core` (new `tests/catalog.rs`: entry mismatches, sources and fetch log, Read-only first, schedule, origin removal; `catalog::tests` for parsing) and `cargo test -p atlas-native` | pass |
| `node --test ui/*.test.ts` (65, with `plugin-store-model.test.ts`), `tsc --noEmit`, `contracts:check`, clippy and fmt on changed files | pass |
| Native suite `plugin-store` (new, release binary, loopback HTTPS store with TEST keys) | pass, 2026-12-06 |
| Native suites `plugin-install`, `plugin-update`, `desktop` | pass, 2026-12-06 |
| `infrawerf-plugins`: `mise run test` at the root (5 catalog tests with TEST keys) and `updates/` harness (10) | pass |

The `plugin-store` suite proves: nothing is fetched at start-up; the schedule fetches only once switched on, and logs it; Refresh shows a plugin's commands and capabilities before download; a catalog with a wrong signature, an entry with another archive hash and an entry listing a command the plugin lacks are each refused, leaving nothing installed; an install is disabled, signed and recorded like a hand install; a plugin from an added catalog offers only Read-only and the core refuses more; an update signed by another key is refused; Check for updates changes nothing until the owner applies the reviewed update; the store server saw only what the owner asked for.

## Open

- **The owner:** create the first-party key (`minisign -G`, steps in `infrawerf-plugins/catalog/README.md`), set `FIRST_PARTY_KEY`, decide whether the public repository keeps its history (the host4 output is in commit `230e18e`), make it public, and publish the first signed release and catalog.
- **T084's acceptance** needs that release: install both plugins from their published addresses on the installed build, and see a tampered archive and catalog refused.
- **Owner review** of the store on the installed build. The tickets stay todo until S13 passes.
