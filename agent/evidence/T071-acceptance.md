# T071 acceptance — trust levels per plugin

Date: 2026-12-02. Feature: F29 / S16. Ticket: T071.
Revision: c5d0561
Result: pass

Branch `docs/pillars`. Nothing was pushed.

## Criteria

- A new plugin starts *sandboxed*; its page says so and lists no changed values (native plugin-install suite).
- *Trusted* and *owner* each change only the values in `LEVEL_TABLE` (Rust tests in `safety_level.rs`, `policy_rules.rs`, `plugin_jobs.rs`).
- Every level change is in the activity log with the previous level (Rust tests).
- The plugin's page shows its level and exactly which values it changes (`safety_effects`, "Safety level" section).
- A hostile plugin cannot raise its own level: no host function mentions a level (test); the hostile view's attempts through the message API (`level`, `level` POST) and Tauri (`plugin_set_level`) all failed, and no `set_safety_level` entry exists in the log (native plugin-views suite).
- `cargo test --workspace` and `mise run check` pass; plugin-views and plugin-install native suites pass on the rebuilt release binary.

## Not covered here

Raising and lowering a level from the interface has no path until the PIN-gated Safety page (T072), so the native journey for that belongs to T072. Until then a level changes only through the test hook, as the ticket specifies.
