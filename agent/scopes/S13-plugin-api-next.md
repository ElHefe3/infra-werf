# S13 — Plugin API, next version

<!-- atlas-scope: {"id":"S13","features":["F26"],"depends_on":["S12"],"window":2,"deferred":false} -->

## Outcome

The plugin API gaps found while building the reference plugin (T051) are closed in the next plugin API version, without widening what a plugin may do on a server.

## Entry and sequence

S12 is complete. The owner activated S13 on 2026-12-05. Each ticket raises the plugin API version or is a fix within it; [the compatibility rule](../../docs/plugin-api/README.md#compatibility-rule) decides which.

Order (owner, 2026-12-05): per-workload results (T056) and findings and an overview across servers (T057) first, because they unblock the updates overview ([S21](S21-update-overview.md)); then the Updates plugin's gaps (T082, T083); then patterns (T054), composed parameters (T055) and clearer errors (T058).

**Scope dependencies:** [S12](S12-extensibility.md). **Budget:** owner-authorised extension; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F26](../features/F26-plugin-api-gaps.md) | T054–T058, T082–T083 | A plugin author writes the backup overview they actually wanted: every backup on every server, with its next run and its user-scope workers, in one place. |

Ticket status is canonical in the feature packets; scope progress is derived. Do not mark this gate complete merely because its files or implementation exist.

## Acceptance gate

- [ ] The reference plugin uses each closed gap, and its workarounds are removed. For T082 and T083 the user is the Updates plugin, in `infrawerf-plugins`.
- [ ] No closed gap lets a pack run something it could not before: no shell, no sudo, no program outside the program rule, no value the owner did not choose or discovery did not find.
- [ ] Plugins written for the previous API version still load and behave as before.

## Verification and refinement

Manifest tests for every new rule; native suites for what the owner sees; the reference plugin's own suite.

## Exclusions and stop boundary

Changing commands, sudo, network access or anything D057, D061 or the program rule refuse. New gaps found while closing these become their own tickets.

## Exit

The reference plugin, rewritten with the new API version, shows every backup across servers.
