# F34 — Applying updates through a plugin

<!-- atlas-feature: {"id":"F34","scope":"S20","depends_on":["F33","F35","F29"],"deferred":true} -->

## Work packet

**Outcome:** From what the Updates plugin reports, the owner can install updates on one server, or on several in an order they approve. Each run is started by the owner and asks for the sudo password, and nothing runs unattended.

**User journey:** Open a server's Updates tab → press Install updates → read exactly what will run → type the sudo password → watch it run → see the new counts. Later: choose several servers → review the order taken from the map → approve → updates run one server at a time and stop at the first failure.

**Scope:** [S20](../scopes/S20-update-apply.md). **Feature prerequisites:** [F33](F33-update-cve-report.md), [F35](F35-update-overview.md), [F29](F29-safety-policy.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation. Feature completion is derived from its tickets and scope gate, not independently marked done.

Context: the later phases of the owner's 2026-12-04 Update and CVE request. Each ticket needs new plugin API and an owner decision before it starts, because it widens what a plugin may do on a server.

## T079 — A reviewed package-upgrade action

<!-- atlas-ticket: {"id":"T079","feature":"F34","status":"deferred","depends_on":["T078","T070"],"evidence":null} -->

**Pillars:** P4, P2, P6

### Outcome and included work

A new plugin action kind, "upgrade packages", beside the workload controls. The Updates plugin offers Install updates on a server, which upgrades the pending packages. It does not change the package sources or add new packages.

### Exclusions

Unattended or scheduled upgrades. Adding, removing or pinning packages. Kernel or distribution upgrades. Automatic reboots.

### Implementation and contracts

This needs an owner decision recorded as a discovery note, because it widens D057 and rule 6 in [SCOPE.md](../SCOPE.md). Under D061:

- sudo needs the owner's exception for this action;
- the run is started by the owner;
- the password is typed each time.

The exact command is fixed by InfraWerf for each package family (for example `apt-get upgrade` with fixed flags), not supplied by the plugin. The owner sees it before typing the password. The full output goes to Plugin activity.

Before upgrading, it checks there is free space for the downloads and for unpacking them. Afterwards, it checks the boot files exist for the installed kernel. A failed transaction is reported as needing attention: on host2 a full disk left `/boot` without a kernel ([D076](../discovery/D076-update-report-commands.md)). If the upgrade leaves a reboot pending, the plugin says so and offers nothing more. The safety policy (T070) decides whether the action can be enabled at all.

**Ticket dependencies:** [T078](F35-update-overview.md), [T070](F29-safety-policy.md).

### Acceptance criteria

- [ ] The owner decision is recorded before any code.
- [ ] Install updates shows the exact command, asks for the sudo password, runs once, and records the output.
- [ ] A scheduled job or a trusted-automation run cannot start it.
- [ ] After a run, the counts and any pending reboot are read again and shown.

### Verification

Core tests for the action and its refusals; a native run against a disposable fixture server; owner review on a server of their choice.

### Evidence and closure

None yet.

### Stop conditions

Stop if the action could run something other than the fixed upgrade command, or run without the password being typed.

## T080 — Updates across servers, in an approved order

<!-- atlas-ticket: {"id":"T080","feature":"F34","status":"deferred","depends_on":["T079"],"evidence":null} -->

**Pillars:** P1, P4, P7

### Outcome and included work

A rollout. The owner chooses several servers; InfraWerf proposes an order from the map's relationships (for example a database before the apps that use it), and the owner can change it. After approval, InfraWerf installs updates one server at a time, using T079 on each.

### Exclusions

Running servers in parallel. Unattended rollouts. Reboots.

### Implementation and contracts

This needs new API that spans servers, because plugin jobs are per server today:

- the rollout keeps the owner's approval for this run only;
- it asks for each server's sudo password as it reaches that server, or once per server at the start, as the owner decides in the design;
- it stops at the first failure and shows what is done and what is not;
- closing InfraWerf mid-rollout uses the T075 close dialog, and a server already updated stays updated.

**Ticket dependencies:** [T079](F34-update-apply.md).

### Acceptance criteria

- [ ] The proposed order follows the map's relationships and the owner can change it before approval.
- [ ] Servers update one at a time, and the rollout stops at the first failure with a clear account.
- [ ] Nothing runs without the owner starting it and typing each password.

### Verification

Core tests for ordering and stopping; a native run across two fixture servers; owner review.

### Evidence and closure

None yet.

### Stop conditions

Stop if a password would have to be stored to finish a rollout.

## T081 — Outside advisories and image registries

<!-- atlas-ticket: {"id":"T081","feature":"F34","status":"deferred","depends_on":["T077"],"evidence":null} -->

**Pillars:** P4, P6

### Outcome and included work

Two decisions to make before any code:

- whether the Updates plugin may check container registries for newer images;
- whether it may use a public CVE feed beyond what the servers' own tools give.

If the owner decides yes, the plugin gets a new brokered capability. It reaches only sites the owner approves, and shows what each request sends.

### Exclusions

Any request that sends server names, addresses or the full package list to a site the owner has not approved.

### Implementation and contracts

First, a privacy note covering:

- what each feed needs to receive (an image name, a package name and version);
- what that reveals about the owner's servers;
- whether the data can be fetched in bulk instead, so the site never sees the owner's list.

Plugins have no network access today. The capability is brokered by the Rust core, limited to approved hosts and logged in Plugin activity. It is a new plugin API version.

**Ticket dependencies:** [T077](F33-update-cve-report.md).

### Acceptance criteria

- [ ] The owner's decision and the privacy note are recorded before any code.
- [ ] If built: a request goes only to an approved host, and Plugin activity shows what it sent.

### Verification

Core tests for the broker's host rule; owner review of the privacy note.

### Evidence and closure

None yet.

### Stop conditions

Stop if the owner declines; the plugin keeps working on its servers' own data.
