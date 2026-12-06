# T083 acceptance — a job may suggest its schedule

Date: 2026-12-06. Feature: F26 / S13. Ticket: T083.
Revision: 48127a6
Result: pass

Branch `feature/s13-api-v3`, from `feature/t057-findings-overview`; nothing pushed. Checked on a release build (`target/release/atlas-native.exe`, 0.1.18) against the disposable Linux fixture only. The fixture image was rebuilt for the new fake `systemctl` answers (`localhost/atlas-linux-fixture:20261026`).

## What changed

A job may give `suggested_every_minutes`, 5 to 1440. The plugin page uses it as the default interval and says "The plugin suggests every N minutes. Nothing runs until you turn a schedule on." The Plugin data tab shows a **Turn on every N minutes** button while the job has no schedule. A v1 or v2 manifest is refused with `invalid_job`. The systemd-backups reference suggests 60 minutes; Updates 1.1.0 suggests 360.

## Criteria

- **The suggested schedule is offered and is not started until the owner confirms it.**
  - Native suite `plugin-backups`: after install and a run by hand, the job had no schedule and the tab offered "every 60 minutes"; pressing the button set a 60-minute schedule and the button went away.
  - Manifest test `a_suggested_schedule_needs_v3_and_the_schedule_bounds`.
