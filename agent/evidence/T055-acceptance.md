# T055 acceptance — composed and user-scope parameters

Date: 2026-12-06. Feature: F26 / S13. Ticket: T055.
Revision: 29ec315
Result: pass

Branch `feature/s13-api-v3`, from `feature/t057-findings-overview`; nothing pushed. Checked on a release build (`target/release/atlas-native.exe`, 0.1.18) against the disposable Linux fixture only. The fixture image was rebuilt for the new fake `systemctl` answers (`localhost/atlas-linux-fixture:20261026`).

## What changed

- A parameter may sit inside an argument with fixed safe text around it (`--unit={unit}`), and may be written `{name:stem}`: the name without its last `.suffix`, so `{unit:stem}.timer` reads a service's timer. One parameter per argument. The composed argument must still be a safe argument, or the run is refused.
- A new source, `user_service`, offers the SSH account's own user services. A run checks the chosen ID against what its own session discovered, as for every source.
- All three need plugin API v3. The plugin page shows the entry as written and explains `{name:stem}`.
- The systemd-backups reference adds **Next run** (`systemctl show … --property=NextElapseUSecRealtime {unit:stem}.timer`), and its job reads it for each backup.

## Criteria

- **The reference plugin shows each backup's next run.**
  - Native suite `plugin-backups`: after the job ran, the Next run card listed `fixture-nightly-backup.service: Thu 2026-11-19 03:00:00 UTC` and `fixture-backup.service: Thu 2026-11-19 03:00:00 UTC`. The restarting backup has no timer of that name, so it showed that nothing was read. The job's log lines end with the next run.
- **A user-scope service can be chosen and is checked against what the session discovered.**
  - Native suite `packs`: a `user_service` parameter offered `fixture-worker.service` and not the system services, and ran it. A system service's ID and a name in place of an ID were refused.
  - Core test `a_parameter_inside_an_argument_and_its_stem_are_composed_safely`; manifest test `composed_parameters_and_user_services_need_v3`.

## Notes

- The stop condition ("composition could produce an argument the owner did not see") holds: the fixed text and the form are in the manifest the owner reviews, the value is a discovered workload, and the result is checked again as a safe argument before it runs.
- The reference plugin itself still reads system backups only; it does not use `user_service`.
