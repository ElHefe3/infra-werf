# S20 — Applying updates through a plugin

<!-- atlas-scope: {"id":"S20","features":["F34"],"depends_on":["S19","S21","S16"],"window":null,"deferred":true} -->

## Outcome

The owner can install updates from the Updates plugin, on one server or across several in an approved order. Every run is started by the owner and asks for the sudo password each time.

## Entry and sequence

Defined on 2026-12-04 as the later phases of the Update and CVE plugin. It is deferred until S19 and S21 are accepted and the owner activates it.

Each ticket widens what a plugin may do, so each starts with an owner decision recorded as a discovery note. T079 comes first, then T080. T081 is independent and may be declined.

**Scope dependencies:** [S19](S19-update-cve-report.md), [S21](S21-update-overview.md), [S16](S16-safety-policy-and-layered-settings.md). **Budget:** deferred; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F34](../features/F34-update-apply.md) | T079–T081 | Install updates on a server with the sudo password, then roll updates across servers in an approved order; optionally check outside registries and feeds. |

Ticket status is canonical in the feature packets; scope progress is derived. Do not mark this gate complete merely because its files or implementation exist.

## Acceptance gate

- [ ] Every upgrade is started by the owner, shows its exact command, and asks for the sudo password. No schedule or automation can start one.
- [ ] A rollout runs one server at a time and stops at the first failure with a clear account.
- [ ] Any outside request goes only to a host the owner approved, and shows what it sent.
- [ ] The owner accepts it on servers of their choice.

## Verification and refinement

Core tests for each new capability and its refusals, native runs against disposable fixture servers, and owner review.

## Exclusions and stop boundary

- Unattended upgrades, reboots, and kernel or distribution upgrades.
- Storing sudo passwords.
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

The owner updates their servers from InfraWerf and accepts the result.
