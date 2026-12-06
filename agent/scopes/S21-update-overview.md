# S21 — Updates across every server

<!-- atlas-scope: {"id":"S21","features":["F35"],"depends_on":["S19","S13"],"window":2,"deferred":false} -->

## Outcome

One overview shows the Updates plugin's counts for every allowed server, and the map marks the servers that need attention.

## Entry and sequence

Split from S19 on 2026-12-05. It needs T056 and T057 from [S13](S13-plugin-api-next.md). Activated on 2026-12-06: offered S21 among the next features, the owner said "Do all you can do without me". T078 is built (InfraWerf: a summary line and stale marks in Findings; the Updates plugin: findings and a summary, on branch `api-v3` of `infrawerf-plugins`) and stays todo until T057 is accepted.

**Scope dependencies:** [S19](S19-update-cve-report.md), [S13](S13-plugin-api-next.md). **Budget:** owner-authorised extension; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F35](../features/F35-update-overview.md) | T078 | Open the overview, see every allowed server's counts, and follow a marked server from the map. |

Ticket status is canonical in the feature packets; scope progress is derived. Do not mark this gate complete merely because its files or implementation exist.

## Acceptance gate

- [ ] The overview lists every allowed server and no other, and marks stale counts.
- [ ] A marked server keeps its schedule running.
- [ ] The owner accepts the overview on the installed build.

## Verification and refinement

Core and native tests; owner review.

## Exclusions and stop boundary

- Installing anything: [S20](S20-update-apply.md).
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

The owner accepts the overview.
