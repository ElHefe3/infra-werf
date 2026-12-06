# T082 acceptance — exit codes that mean success

Date: 2026-12-06. Feature: F26 / S13. Ticket: T082.
Revision: bab09b9
Result: pass

Branch `feature/s13-api-v3`, from `feature/t057-findings-overview`; nothing pushed. Checked on a release build (`target/release/atlas-native.exe`, 0.1.18) against the disposable Linux fixture only. The fixture image was rebuilt for the new fake `systemctl` answers (`localhost/atlas-linux-fixture:20261026`).

## What changed

A pack command may list `ok_exit_codes`: 1 to 8 different codes from 1 to 255 besides 0 that mean the program ran normally. Its output is then read as usual. Any other non-zero code still fails, and a timeout or output limit never counts. A v1 or v2 manifest is refused with the new code `invalid_exit_codes`. The plugin page shows the codes beside the command. Documented in `docs/plugin-api/packs.md`.

## Criteria

- **A collector with `ok_exit_codes: [2]` reads `checkupdates`' empty output as no rows, and exit 1 still fails.**
  - Core test `listed_exit_codes_mean_the_program_ran_normally`.
  - The Updates plugin's harness (branch `api-v3` of `infrawerf-plugins`, commit 6487d5e): with exit 2 and no output, the job reports 0 pending and never asks for `pending-local`. All 8 harness tests pass against this InfraWerf.
  - Native suite `packs`, over real SSH: `grep -c` with no match (exit 1) and `ok_exit_codes: [1]` read "0"; without the list it failed, and a missing file (exit 2) still failed.
- **Older API versions refuse the field.**
  - Manifest test `ok_exit_codes_need_v3_and_stay_within_their_bounds`, and the invalid fixture `invalid_exit_codes.json`.

## Notes

- **The Updates plugin keeps `pending-local`** for a real `checkupdates` failure (exit 1, for example no network). It no longer runs it to tell "nothing pending" apart.
- **Updates 1.1.0 is on a branch,** because the installed InfraWerf 0.1.18 refuses a v3 manifest. Its `main` stays on 1.0.0 until an InfraWerf with v3 is installed.
