# T058 acceptance — clear errors for a module's command

Date: 2026-12-06. Feature: F26 / S13. Ticket: T058.
Revision: 35e2ceb
Result: pass

Branch `feature/s13-api-v3`; nothing pushed. Checked on a release build against the disposable Linux fixture only. One case, `not_granted`, is shown by its code path only (below).

## What changed

A job's `run_command` checks before it runs and answers:

- `unknown_command`: the plugin has no command with that `contribution_id`;
- `not_granted`: the owner does not allow the command on that server;
- `bad_request`: the parameters are not exactly the declared ones;
- `unknown_workload`: a parameter is not the ID of a workload of the right kind in the server's saved inventory, for example a name;
- `failed`: InfraWerf could not run it there. When the run is refused after these checks passed, InfraWerf checks again; if the command is still allowed, the answer is `failed` (no SSH access, or the session did not find the workload).

Before, every failure answered `not_granted`. Additive within sandbox contract 1; documented in `docs/plugin-api/logic.md`.

## Criteria

- **Each case answers its own code; a sandbox test shows all four.**
  - Native suite `plugin-jobs`, with the new fixture plugin `scripts/fixtures/command-errors` (its job calls `run_command` four ways and logs each answer): `unknown_command`, `unknown_workload` for a name in place of an ID, `bad_request` for a missing parameter, and a run that worked. On a server InfraWerf cannot reach (no SSH alias), the same call answered `failed`.
  - **`not_granted` is not shown in a run.** A job is offered only where its reading capabilities, which include `run_approved_command`, are allowed, and every command needs the same two. So inside a run the check sees the command as allowed unless the owner withdraws it mid-run; that path is the re-check above. The fixture's module is checked against its source by `job_modules_match_their_sources`.

## Notes

- The first native run answered `not_granted` on the unreachable server, because InfraWerf refuses there with the same internal code as a permission refusal. That is what the re-check fixes.
