# T070 acceptance — safety rule inventory and policy object

Date: 2026-12-02. Feature: F29 / S16. Ticket: T070.
Revision: 8375ee3
Result: pass

Branch `docs/pillars`. Nothing was pushed.

## Criteria

- The inventory ([D073](../discovery/D073-safety-rule-inventory.md)) lists every refusing rule with default, purpose and recommendation; the owner marked each row on 2026-12-02.
- Every rule marked Setting reads from the policy object (`crates/atlas-core/src/policy.rs`).
- A test per setting proves the strict default refuses and a loosened value allows, and that no other rule changes (`crates/atlas-core/tests/policy_rules.rs`).
- `cargo test --workspace` passes.
- All 19 native suites pass against the release build. Six needed their interface lookups updated for T066 (commit 8375ee3); none changed what it asserts about behaviour. See [D074](../discovery/D074-native-suites-stale-since-t066.md).

## Native suites

desktop, ssh, health, inventory, files, terminal, elevation, workloads, workload-control, monitoring, packs, plugin-views and plugin-backups passed first; file-changes, apps, pack-map, plugin-install, plugin-update and plugin-jobs passed after the lookup updates. The suites were run individually against one release build rather than as a single sequential run.
