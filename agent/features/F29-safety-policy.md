# F29 — Safety rules as policy

<!-- atlas-feature: {"id":"F29","scope":"S16","depends_on":["F20"],"deferred":false} -->

## Work packet

**Outcome:** Every safety rule the owner agrees can be loosened is a named setting with a default, and each plugin has a trust level that overlays it.

**User journey:** The owner reads the inventory of every safety rule and marks each as a setting or fixed → the rules read from one policy that behaves exactly as today → a plugin gets a trust level that changes only the values its table lists.

**Scope:** [S16](../scopes/S16-safety-policy-and-layered-settings.md). **Feature prerequisites:** [F20](F20-plugin-permissions.md). The Safety settings page and the PIN gate are in [F31](F31-safety-settings-page.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation.

Context: [D070](../discovery/D070-owner-adopts-pillars.md) records that safety is a default, not a hard barrier; that only the owner may change policy, with the PIN; and that three trust levels (sandboxed, trusted, owner) and three profiles (strict, balanced, open) are adopted. Activated by the owner on 2026-12-02.

## T070 — List every rule and put them behind a policy object

<!-- atlas-ticket: {"id":"T070","feature":"F29","status":"done","depends_on":["T041","T042"],"evidence":"../evidence/T070-acceptance.md"} -->

**Pillars:** P2, P3, P4

### Outcome and included work

A written inventory of every rule that refuses something today, and a policy object in `atlas-core` that those rules read from. With the default policy, behaviour is identical to now.

### Exclusions

Changing any default; a settings screen; trust levels and profiles (T071, T072); any rule the owner has not agreed can become a setting.

### Implementation and contracts

Inventory in a discovery note: each `ManifestRule`, each capability the registry refuses, each sandbox limit, each host function that is withheld, each pack argument rule, and each [SCOPE.md](../SCOPE.md) rule. For each, state its default, what it protects, and a recommendation: *setting* or *stays fixed*. The owner decides each one; a rule marked *stays fixed* or undecided is not made a setting.

The policy is a typed, versioned structure with a strict default. Enforcement reads the policy at the point of refusal. A policy value is part of the signed-plugin and permission checks, not a second path around them. Rules the owner approved as settings are read from the policy; the rest remain constants.

**Ticket dependencies:** [T041](F20-plugin-permissions.md), [T042](F20-plugin-permissions.md).

### Acceptance criteria

- [x] The inventory lists every refusing rule with default, purpose and recommendation, and the owner has marked each one.
- [x] Every rule marked *setting* reads from the policy object.
- [x] With the default policy, all existing Rust tests and native suites pass unchanged.
- [x] A test per setting proves it refuses under the default and allows when set, and that no other rule changes.

### Verification

Existing native suites and Rust tests; the new per-setting tests; owner review of the inventory.

### Evidence and closure

Inventory written 2026-12-02: [D073](../discovery/D073-safety-rule-inventory.md). The owner marked every row on 2026-12-02; the policy object is built (`crates/atlas-core/src/policy.rs`) and every Setting row reads from it. `cargo test --workspace` passes (2026-12-02). All 19 native suites pass (2026-12-02); six needed interface-lookup updates for T066 ([D074](../discovery/D074-native-suites-stale-since-t066.md)). Evidence: [T070-acceptance](../evidence/T070-acceptance.md).

### Stop conditions

Stop if a rule cannot be made a setting without letting a key, password or raw session reach a plugin or the frontend; record a discovery and ask the owner.

## T071 — Trust levels per plugin

<!-- atlas-ticket: {"id":"T071","feature":"F29","status":"done","depends_on":["T070"],"evidence":"../evidence/T071-acceptance.md"} -->

**Pillars:** P2, P3, P4

### Outcome and included work

Each plugin has a trust level: *sandboxed* (today's behaviour), *trusted* (looser limits and more host functions) and *owner* (full freedom, only for plugins the owner installed, with a warning). The level sets which policy values apply to that plugin.

### Exclusions

Changing a level from inside a plugin; automatic promotion; third-party plugins at *owner* level.

### Implementation and contracts

A level is stored per plugin and applied as an overlay on the policy. Each level lists exactly which values it changes, in a table the owner can read on the plugin's page. Changing a level is recorded in the activity log with the previous level. The PIN gate that protects the change arrives with the Safety page ([T072](F31-safety-settings-page.md)); until then a level can be changed only through a test hook, not by the owner or a plugin. A plugin's own code and manifest cannot request or read its level beyond what its page shows.

**Ticket dependencies:** [T070](#t070--list-every-rule-and-put-them-behind-a-policy-object).

### Acceptance criteria

- [x] A new plugin starts *sandboxed* and behaves exactly as today.
- [x] A trusted and an owner plugin each gain only the values their table lists.
- [x] Every change of level appears in the activity log with the previous level.
- [x] A hostile plugin that tries to raise its own level is refused.

### Verification

Rust tests per level; the hostile-view fixture extended with a level-change attempt; a native journey for raising and lowering a level.

### Evidence and closure

Code built 2026-12-02 ahead of T070's closure (status stays todo until the native suites pass for T070): `crates/atlas-core/src/safety_level.rs` (table `LEVEL_TABLE`), `plugin_level` and the gated `plugin_set_level_gated` in `plugin_host.rs`, applied to sandbox limits (`jobs.rs`) and the page policy (`ViewServer::start_at`). Trusted multiplies fuel x4, memory x4, host calls x5; owner x10, x8, x25 and its page may use the policy's listed origins. A level resets on disable, removal, reinstall and a changed manifest; the owner level needs an install record. Rust tests pass. The hostile view now attempts to raise its own level and fails; the plugin page shows its level and changed values. The native journey for raising and lowering moves to T072, where the PIN-gated control exists. Evidence: [T071-acceptance](../evidence/T071-acceptance.md).

### Stop conditions

Stop if a level requires a plugin to hold a secret it cannot hold today.
