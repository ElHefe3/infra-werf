# Systemd backups — reference plugin

A plugin for a real need: knowing whether your servers' backups ran. It suits backups that run as systemd services, usually started by timers (restic, borgmatic, rsync scripts and the like), whatever tool they use. It reads everything with `systemctl` through your own SSH access. It needs no root, never sees a backup repository or its password, and changes nothing.

It is built only with InfraWerf's public plugin API (v3) and is the example the [plugin documentation](../../docs/plugin-api/README.md) points to for packs and jobs together.

## What it adds

| Contribution | Where | What it reads |
| --- | --- | --- |
| Failing backups | Plugin data tab, as a list of workloads | System services with "backup" in their name that failed or are stuck restarting: `systemctl list-units --all --type=service --state=failed,auto-restart … *backup*.service`. `systemctl` matches the pattern itself; no shell reads it. |
| Failing user backups | Plugin data tab | The same for the SSH account's own user services. |
| System state | Plugin data tab, and a badge on the server's card | `systemctl is-system-running`. `degraded` means some unit failed. |
| Last result | Plugin data tab, for a backup you choose | The service's last `Result`. `success` is healthy. |
| Last finished | Plugin data tab, for a backup you choose | When its last run ended. |
| Restarts since started | Plugin data tab, for a backup you choose | How often systemd restarted it. A rising number means a restart loop. |
| Started by | Plugin data tab, for a backup you choose | The timer that starts it. |
| Next run | Plugin data tab, for a backup you choose | When its timer fires next: `systemctl show … --property=NextElapseUSecRealtime {unit:stem}.timer`, so `lab-backup.service` reads `lab-backup.timer`. |
| Check backups | A job in the Plugin data tab | Finds every system service with "backup" in its name in the server's saved inventory. For each, it reads the last result, last finish, restarts and next run, then writes one line per backup and how many are failing. Each backup's last result then shows in the Plugin data tab, and each failing backup is a finding: the server's card shows "⚑ Check backups: N need attention", and **Findings** in the main menu lists them across every server where you allow the plugin. You can run it or set a schedule for it. |

## Install and allow

1. In InfraWerf, **Settings → Plugins → Install a plugin**, from this folder (or a `.zip` of it).
2. On the plugin's page, read the commands, choose **Read-only**, and enable it.
3. For each server, allow **read saved state**, **use your SSH access** and **run a read-only command**.
4. Open the server's workspace, refresh its inventory, and use the **Plugin data** tab. To keep the overview current, set a schedule for **Check backups** on the plugin's page.

Read-only is enough: the plugin never asks for a change.

## The job's source

`job.wasm` is built from the Rust crate in [`../systemd-backups-job`](../systemd-backups-job/src/lib.rs). The crate sits outside this folder, so installing the plugin copies only what it runs. To rebuild:

```powershell
rustup target add wasm32-unknown-unknown
mise run exec -- python -I scripts/build_example_job.py
```

`--check` confirms that the committed module matches its source. The build replaces local paths with neutral ones, so it gives the same bytes on every PC.

## Limits

- **Needs InfraWerf with plugin API v3.** It uses findings, a suggested schedule, the unit pattern and `{unit:stem}`. The gaps it found in v2 are recorded in [F26](../../agent/features/F26-plugin-api-gaps.md).
- **System backups only.** The job and the per-backup commands read system services. A pack can now offer user services (`user_service`), but this example does not.
- **A backup without a timer of the same name** has no next run here: "not known".

