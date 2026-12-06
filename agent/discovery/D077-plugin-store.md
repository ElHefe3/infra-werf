# D077 — A plugin store on top of today's install path

Date: 2026-12-05. State: decided 2026-12-06 (below); four decisions were the owner's. Affected tickets: T084, T085, T086. Related: [S22](../scopes/S22-plugin-store.md), [F36](../features/F36-plugin-store.md), [D058](D058-plugin-install-sources-and-signatures.md), [F22](../features/F22-plugin-install-integrity.md).

## Why this matters

The owner talked through a plugin store on 2026-12-05, after moving the first-party plugins (Containers and Updates) into one repository, `ElHefe3/infrawerf-plugins` on GitHub (private). Today a plugin is installed by choosing a folder, an archive or an HTTPS address by hand. A store makes finding, installing and updating plugins one place, without weakening what install already checks.

## What exists

- **Install** (T045, D058): from a folder, a zip or .tar.gz, or an `https://` address. InfraWerf contacts the internet only when the owner presses Install, fetches only that address, and stops at 5 MiB or 30 seconds.
- **Signatures** (D058): minisign. InfraWerf trusts no key by itself: the owner pastes the author's public key, and from then on a missing or wrong signature refuses the install. The plugin's page shows the verified key ID.
- **Review** (T045–T046): an installed plugin stays switched off until the owner enables it and chooses a trust level. An update that adds or changes any command, capability or access switches it off again until reviewed.
- **Reproducible builds:** each plugin's `build.py` strips local paths, and `mise run check` confirms the built files match their sources.

## Proposed design

1. **Catalog.** One `index.json` per catalog, signed with minisign. Each entry gives the plugin's id, name, description, version, minimum InfraWerf version, commands and capabilities, archive address, archive SHA-256 and signing key ID.
2. **Sources.** The owner adds a catalog in Settings → Plugins with its address and public key, like adding a package repository. The first-party catalog is the first source.
3. **Store tab.** Lists each source's plugins with what they run, before anything is downloaded. Install fetches the archive and refuses it unless its SHA-256 matches the catalog, its signature matches the catalog's key, and its manifest matches what the catalog listed. Then today's path takes over: installed switched off, trust level and per-server permissions chosen by the owner.
4. **Updates.** "Check for updates" fetches each catalog again and marks plugins with a newer version. Applying one is T046's reviewed update.
5. **Publishing** (`infrawerf-plugins`): a tag such as `updates-v1.1.0` builds, checks and packages that plugin. The owner signs the archive and the catalog with minisign on their own PC, so the private key never sits in CI. The signed files are then uploaded.

Fetching a catalog is a new kind of request, but of the same sort as T045: an address the owner chose, fetched when the owner presses a button, with the same size and time limits.

## The owner's decisions

1. **Hosting.** The repository is private, and InfraWerf cannot download from a private GitHub repository without a token. Either make it public (after removing host4's captured output from `updates/harness/captured`), or publish only the release files somewhere public, such as GitHub Pages or the owner's own site.
2. **A built-in first-party catalog.** Shipping the owner's key inside InfraWerf makes setup one click, but changes D058's rule that InfraWerf trusts no key by itself. Keeping the rule means adding the catalog once by hand.
3. **Automatic update checks.** Today InfraWerf goes online only when the owner presses a button. Scheduled checks would be new outbound traffic; proposed as a setting, off by default.
4. **Third-party catalogs.** The same source mechanism covers them. Proposed: allowed later, with Read-only as the only trust level offered at first install from them.

## Decided (2026-12-06)

Asked for the next feature, the owner activated S22 and chose:

1. **Hosting: make `infrawerf-plugins` public.** Done first: the Updates harness's real host4 output was replaced by a made-up Arch sample. The catalog is served from the repository (`catalog/index.json` on `main`, through `raw.githubusercontent.com`), and each archive is a GitHub release asset. The old output is still in the repository's history (commit `230e18e`); the owner decides whether to publish with that history or a fresh one.
2. **Built-in first-party key.** This changes D058's "no key is trusted by default" for this one catalog only: InfraWerf ships its address and key, and still trusts no other key. Until the owner creates the key (`minisign -G`), `FIRST_PARTY_KEY` is empty and no catalog is built in.
3. **Scheduled update checks: a setting, off by default.** Every 6 hours, every day or every week. A scheduled check only fetches catalogs; each fetch is logged as scheduled. Nothing is installed or updated without the owner.
4. **Third-party catalogs: allowed, Read-only first.** Built now with the same mechanism: a plugin from a catalog the owner added can be enabled only Read-only the first time, enforced in the core.

One change from the proposed design: entries carry `api_version` instead of a minimum InfraWerf version, because InfraWerf checks support by plugin API version. Format: [docs/plugin-api/catalog.md](../../docs/plugin-api/catalog.md).

## Order

T084 (signed releases and the catalog) needs only today's InfraWerf. T085 (sources and the Store tab) and T086 (update checks) change InfraWerf, and go after S13 so the store does not have to carry the API gaps T082 and T083.
