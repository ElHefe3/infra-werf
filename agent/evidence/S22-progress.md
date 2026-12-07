# S22 progress — the plugin store

Date: 2026-12-06, updated 2026-12-07. Scope: S22. Feature: F36. Tickets: T084, T085, T086.
Revision: pending
Result: pending the owner's review on the installed build

InfraWerf branch `feature/s13-api-v3`; the catalog and its tools on `main` of the public `ElHefe3/infrawerf-plugins` (a fresh history, `127162b`; the catalog in `0983a63`). Nothing is installed on the owner's workspace. The owner's decisions are in [D077](../discovery/D077-plugin-store.md).

## Built

- **T084 (infrawerf-plugins):** `scripts/catalog.py` builds `catalog/index.json` from each plugin's signed archive and checks a signed catalog against the archives; `scripts/minisign.py` verifies minisign signatures in plain Python; `catalog/README.md` gives the owner's key and release steps. The Updates harness's real host4 output is replaced by a made-up Arch sample before the repository goes public.
- **T085 (InfraWerf):** `atlas_core::catalog` reads and checks catalogs (format 1, [docs/plugin-api/catalog.md](../../docs/plugin-api/catalog.md)); Settings → Plugin store lists each catalog's plugins with what they ask for and run before anything is downloaded; install is today's install from an address with the entry's SHA-256 and the catalog's key, plus a check that the manifest is the one listed. The first-party catalog and key are built in (D077-2); `FIRST_PARTY_KEY` is the owner's key 9D28377ACDE25041 (Ed25519, created 2026-12-07 with `minisign -G -E`), also published as `catalog/first-party.pub`. A plugin from a catalog the owner added is enabled Read-only only, the first time (D077-4), enforced in `plugin_enable`.
- **T086 (InfraWerf):** Check for updates fetches every catalog and marks newer versions; Check update goes through T046's reviewed update and is refused (`different_signer`) unless the installed version was verified with the catalog's key. A schedule (every 6 hours, day or week) is off by default (D077-3); a scheduled check only fetches, and each fetch is logged as scheduled.

## The first signed release (T084, 2026-12-07)

The owner created the key and signed on their own PC; the private key stayed there (no key file or secret key text in any commit of `infrawerf-plugins`). Releases `updates-v1.1.0`, `health-v1.0.0` and `containers-v1.2.0` each carry the archive and its `.minisig`. `catalog/index.json` lists Containers 1.2.0, Server health 1.0.0 and Updates 1.1.0 at those release addresses and is signed by the same key; `.gitattributes` keeps its bytes exact on checkout.

| Check | Result |
| --- | --- |
| `mise run check` in `containers/`, `health/`, `updates/`: each archive matches its source | pass |
| `mise run catalog-check`: the catalog is signed and matches every archive | pass |
| Each published archive downloaded from GitHub has the catalog's SHA-256; the live `index.json` is byte-identical to the signed one | pass |
| `cargo test -p atlas-core --test first_party_live -- --ignored` (network): the built-in catalog verifies; every plugin installs through the store's path from its release address; an archive with one byte changed is refused (`hash_mismatch`, and `signature_invalid` against the signature alone); a catalog with an archive address swapped is refused (`signature_invalid`), and another key cannot vouch for it | pass, 3 tests |
| `scripts/verify_native_first_party_live.mjs` on the release binary (`pnpm tauri build --no-bundle`), no test override or test certificate: Settings → Plugin store lists the built-in catalog with key 9D28377ACDE25041; Refresh verifies the live catalog; Install puts each of the three plugins in place from its GitHub address, disabled, recorded with the key | pass |

## Checks

| Check | Result |
| --- | --- |
| `cargo test -p atlas-core` (new `tests/catalog.rs`: entry mismatches, sources and fetch log, Read-only first, schedule, origin removal; `catalog::tests` for parsing) and `cargo test -p atlas-native` | pass |
| `node --test ui/*.test.ts` (65, with `plugin-store-model.test.ts`), `tsc --noEmit`, `contracts:check`, clippy and fmt on changed files | pass |
| Native suite `plugin-store` (new, release binary, loopback HTTPS store with TEST keys) | pass, 2026-12-06 |
| Native suites `plugin-install`, `plugin-update`, `desktop` | pass, 2026-12-06 |
| With the key built in (2026-12-07): `cargo test --workspace` and the native `plugin-store` suite on the new release binary | pass |
| `infrawerf-plugins`: `mise run test` at the root (5 catalog tests with TEST keys) and `updates/` harness (10) | pass |

The `plugin-store` suite proves: nothing is fetched at start-up; the schedule fetches only once switched on, and logs it; Refresh shows a plugin's commands and capabilities before download; a catalog with a wrong signature, an entry with another archive hash and an entry listing a command the plugin lacks are each refused, leaving nothing installed; an install is disabled, signed and recorded like a hand install; a plugin from an added catalog offers only Read-only and the core refuses more; an update signed by another key is refused; Check for updates changes nothing until the owner applies the reviewed update; the store server saw only what the owner asked for.

## Open

- **T084's verification on the installed build:** proved above on the release binary; an installer with the key is not built yet, so the 0.1.19 installer under review stays as it is.
- **Owner review** of the store on the installed build. The tickets stay todo until S13 passes.
