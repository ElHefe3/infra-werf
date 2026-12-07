# F36 — Plugin store

<!-- atlas-feature: {"id":"F36","scope":"S22","depends_on":["F22","F26","F33"],"deferred":false} -->

## Work packet

**Outcome:** The owner finds, installs and updates plugins from catalogs they chose, with every download checked against a signed catalog and every install going through today's review.

**User journey:** Add a catalog with its public key → open the Store tab and read what a plugin runs → Install → enable it and choose its trust level as today → later, Check for updates → review and apply an update.

**Scope:** [S22](../scopes/S22-plugin-store.md). **Feature prerequisites:** [F22](F22-plugin-install-integrity.md), [F26](F26-plugin-api-gaps.md), [F33](F33-update-cve-report.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation. Feature completion is derived from its tickets and scope gate, not independently marked done.

Context: the owner talked through a store on 2026-12-05. The design and four open decisions are in [D077](../discovery/D077-plugin-store.md).

## T084 — Signed releases and the first-party catalog

<!-- atlas-ticket: {"id":"T084","feature":"F36","status":"todo","depends_on":["T077"],"evidence":null} -->

**Pillars:** P3, P4

### Outcome and included work

In `infrawerf-plugins`, a release step per plugin: a tag such as `updates-v1.1.0` builds, checks and packages that plugin, the owner signs the archive with minisign on their own PC, and the signed archive and an updated, signed `index.json` are published where InfraWerf can fetch them.

### Exclusions

Any change to InfraWerf. Signing in CI.

### Implementation and contracts

The catalog format is defined here and documented in `docs/plugin-api/`. Each entry: id, name, description, version, minimum InfraWerf version, commands, capabilities, archive address, SHA-256, key ID. Where it is published follows the owner's hosting decision ([D077](../discovery/D077-plugin-store.md) decision 1).

**Ticket dependencies:** [T077](F33-update-cve-report.md).

### Acceptance criteria

- [ ] A tagged release produces an archive that `mise run check` confirms matches its source, and that today's InfraWerf installs from its HTTPS address with the owner's public key.
- [ ] The catalog is signed, lists both first-party plugins, and its entries match their archives.
- [ ] The private key is never written to the repository or to CI.

### Verification

Install both plugins from their published addresses on the installed build, with the key; a tampered archive and a tampered catalog are both refused.

### Evidence and closure

Draft: [S22 progress](../evidence/S22-progress.md). Tools built and tested with TEST keys (2026-12-06). The owner's key, the public repository, three signed releases and the signed catalog are published (2026-12-07); installs from them and both tamper refusals pass on the release binary. Waits for the installed build and the owner's review.

### Stop conditions

Stop if publishing would need the private key outside the owner's PC.

## T085 — Catalog sources and the Store tab

<!-- atlas-ticket: {"id":"T085","feature":"F36","status":"todo","depends_on":["T084","T046"],"evidence":null} -->

**Pillars:** P2, P4, P5

### Outcome and included work

- Settings → Plugins → Sources: add, list and remove catalogs, each with an address and a public key. Fetched only when the owner presses Refresh.
- A Store tab that lists each source's plugins, with description, version, commands and capabilities, before anything is downloaded.
- Install from the store: the archive must match the catalog's SHA-256, its signature and its listed manifest, and then follows today's install path, switched off until reviewed.

### Exclusions

Automatic fetching. Ratings, search across sources, payments.

### Implementation and contracts

Reuses T045's HTTPS client, limits and minisign check. A refused install names which check failed. Whether the first-party catalog is built in, and how third-party sources are trusted, follow the owner's decisions in [D077](../discovery/D077-plugin-store.md) (2 and 4).

**Ticket dependencies:** [T084](F36-plugin-store.md), [T046](F22-plugin-install-integrity.md).

### Acceptance criteria

- [ ] A catalog is fetched only when the owner presses Refresh, and every fetch is shown in Plugin activity.
- [ ] The Store tab shows what a plugin runs before it is downloaded.
- [ ] An archive whose hash, signature or manifest differs from its catalog entry is refused with the reason.
- [ ] A plugin installed from the store is switched off until the owner enables it, exactly as a hand-installed one.

### Verification

Core tests for the catalog and each refusal; a native suite against a loopback HTTPS catalog; owner review on the installed build.

### Evidence and closure

Draft: [S22 progress](../evidence/S22-progress.md). Built 2026-12-06; the native `plugin-store` suite passes. Waits for T084's first signed catalog and the owner's review.

### Stop conditions

Stop if the store would need InfraWerf to trust a key the owner did not choose, unless the owner decided otherwise in D077.

## T086 — Update checks from the store

<!-- atlas-ticket: {"id":"T086","feature":"F36","status":"todo","depends_on":["T085"],"evidence":null} -->

**Pillars:** P4, P2

### Outcome and included work

"Check for updates" fetches every source again and marks installed plugins with a newer version. Applying one is T046's reviewed update. If the owner decides so (D077 decision 3), a setting checks on a schedule, off by default.

### Exclusions

Applying an update without the owner's review.

### Implementation and contracts

An update from the store must be signed by the same key as the installed version. T046 only shows a different or missing key before applying; the store refuses it. A catalog that lists an older version than the one installed is shown, not applied.

**Ticket dependencies:** [T085](F36-plugin-store.md).

### Acceptance criteria

- [ ] Check for updates marks each plugin with a newer signed version and changes nothing until the owner applies it.
- [ ] An update signed by another key is refused.
- [ ] Any scheduled check is off by default and shown in Plugin activity.

### Verification

Core tests; the `plugin-update` native suite extended with a catalog; owner review.

### Evidence and closure

Draft: [S22 progress](../evidence/S22-progress.md). Built 2026-12-06 with T085; the same suite covers update checks, the different-key refusal and the schedule.

### Stop conditions

Stop if an update could be applied without review.
