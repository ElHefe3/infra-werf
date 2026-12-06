# S22 — Plugin store

<!-- atlas-scope: {"id":"S22","features":["F36"],"depends_on":["S12","S13","S19"],"window":2,"deferred":false} -->

## Outcome

The owner installs and updates plugins from signed catalogs they chose, through the same review as today.

## Entry and sequence

Defined on 2026-12-05 from the owner's discussion ([D077](../discovery/D077-plugin-store.md)). Four decisions are open there: hosting, a built-in first-party catalog, automatic update checks and third-party catalogs. They are settled at activation. T084 needs only today's InfraWerf; T085 and T086 go after [S13](S13-plugin-api-next.md).

Activated on 2026-12-06: asked for the next feature, the owner chose the store and settled all four decisions (D077): make `infrawerf-plugins` public, build the first-party key in, scheduled update checks as a setting that is off by default, and other catalogs with Read-only as the only trust at first enable. T085 and T086 are built on `feature/s13-api-v3` and T084's tools on `api-v3` of `infrawerf-plugins`; the tickets stay todo until S13 passes, and all three wait for the owner's key, the repository going public and the first signed release.

**Scope dependencies:** [S12](S12-extensibility.md), [S13](S13-plugin-api-next.md), [S19](S19-update-cve-report.md). **Budget:** owner-activated extension; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F36](../features/F36-plugin-store.md) | T084–T086 | Add a catalog, read what a plugin runs, install it, and later review its updates. |

Ticket status is canonical in the feature packets; scope progress is derived. Do not mark this gate complete merely because its files or implementation exist.

## Acceptance gate

- [ ] Every archive installed from a catalog matches the catalog's hash, signature and listed manifest, or is refused with the reason.
- [ ] InfraWerf fetches a catalog only as the owner decided, and every fetch is shown in Plugin activity.
- [ ] A plugin from the store is reviewed exactly like a hand-installed one, and so is its update.
- [ ] The owner accepts the store on the installed build.

## Verification and refinement

Core tests, a native suite against a loopback HTTPS catalog, and owner review.

## Exclusions and stop boundary

- Payments, ratings and accounts.
- Signing in CI.
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

The owner accepts the store.
