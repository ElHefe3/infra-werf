# T035 — Independent review of the forwarded web view

Date: 2026-12-06. Reviewer: a separate agent session (not the builder of T035). Reviewed commit `5337923` on `feature/s13-api-v3`. No product code was changed. One throwaway proof is in `.tools/t035-review/inprivate-cookies/` (ignored folder); its output is in `run1-with-other-inprivate.txt` and `run2-no-other-inprivate.txt` there.

## Verdict

The boundaries T035 was built to hold do hold. The SSH child can only listen on `127.0.0.1`. Its forward goes only to the server's `localhost`, or to an address the latest discovery reported. No input reaches the ssh argv except validated numbers, a validated IP literal and an alias checked with `hostname()`. A page in an application window cannot invoke InfraWerf commands or events, cannot open new windows and cannot navigate the top-level frame off its tunnel origin. Every close path I could trace ends the OpenSSH child.

One claim is **false**: "InPrivate (no cookies or storage survive it)" (`apps.rs:5`). All application windows and all plugin views are InPrivate webviews in the same WebView2 environment and default profile, so they share **one** InPrivate cookie jar. Cookies are scoped by host, not port. So every application on `127.0.0.1` sees every other application's cookies, whichever server it runs on (finding 1). I proved this with the same wry/WebView2 versions. A server's application received another server's `HttpOnly; SameSite=Strict` session cookie after that server's window had been closed, because one other InPrivate webview was still open. Fix 1 before T035 closes. Finding 2 makes finding 1 reachable for a local process. Fix it too, or at least the cookie part. The rest are low or informational.

| # | Severity | Finding |
| --- | --- | --- |
| 1 | **High** | All application windows and plugin views share one InPrivate cookie jar; cookies for `127.0.0.1` cross servers, apps and plugin views |
| 2 | Medium | The readiness check accepts any listener on the reserved port, not only OpenSSH's; the window can open another local process's page |
| 3 | Low | A `Tunnel` (tun device forwarding) setting in the SSH config is neither refused nor overridden |
| 4 | Low | The `ssh -G` forward check resolves a different command line than the one that runs, and has no timeout |
| 5 | Low | A specific-address destination is authorised by whatever the server's discovery reports, so it can be any host the server can reach |
| 6 | Low | Application windows have no download or permission policy (plugin views deny downloads) |
| 7 | Low | Only the top-level frame is held to the tunnel origin; subframes, `fetch` and WebRTC can reach any origin |
| 8 | Low | The ssh child joins the kill-on-close job only after it starts; a crash in that gap orphans it |
| 9 | Info | The PIN's 5-minute unlock lapsing does not end tunnels; only an explicit Lock does |
| 10 | Info | Discovery favicons are decoded in the privileged main webview after a magic-byte check only |
| 11 | Info | IPC isolation confirmed by reading: capability, `local_desktop`, new windows, `is_local_url`, events |
| 12 | Info | The window title says `localhost:<port>` for specific-address apps |

## How it was reviewed

- **Source reading:** `crates/atlas-core/src/tunnel.rs`, the tunnel parts of `ssh.rs`, `files.rs` (discovery runner), `src-tauri/src/workspace/tunnels.rs`, `workspace/packs.rs` (`open_pack_app`), `workspace/views.rs` (for comparison), `apps.rs`, `lib.rs` (`local_desktop`, `pin_lock`, background tick, window events), `capabilities/default.json`, `tauri.conf.json`, `ui/remote-apps.tsx`, `ui/remote-apps-model.ts`. I also read wry 0.57.1 (`webview2/mod.rs`: controller options, `NavigationStarting`, `NewWindowRequested`), tauri-runtime-wry 2.12.3 and tauri 2.12.5 (`webview/mod.rs`), all locked in `Cargo.lock`.
- **Tests:** `cargo test -p atlas-core --lib --locked tunnel`: 8 passed. It ran with a private target directory under `.tools/t035-review/` so it would not collide with another session.
- **ssh -G checks:** I ran the system client (`OpenSSH_for_Windows_9.5p2`) against throwaway config files in `.tools/t035-review/`, with no network contact. A `Tunnel point-to-point` entry is reported as `tunnel point-to-point` without `ClearAllForwardings` and as `tunnel false` with it. A `Match exec` block's `LocalForward` is reported by `-G`.
- **Cookie proof:** `.tools/t035-review/inprivate-cookies/` is a 90-line wry 0.57.1 + tao 0.37.2 program, built offline against InfraWerf's `Cargo.lock`, with a temporary data folder. It runs two loopback HTTP servers, A and B. Server A sets `httpOnlyA=secret; HttpOnly; SameSite=Strict`, and its page sets `visibleA=1`. The program opens InPrivate window A, closes it, then opens InPrivate window B. A third InPrivate webview (`about:blank`) stands in for a plugin view or another app window. Run it with `NO_KEEP=1` to make the third webview non-private.
- **Not run:** InfraWerf itself, the native suites and any real server, as the brief required. (By mistake, my first `mise run exec -- cargo build` built the InfraWerf workspace into `.tools/t035-review/inprivate-cookies/target/`. Nothing was run from it, and the folder can be deleted.)

## Findings

### 1. High — All application windows and plugin views share one InPrivate cookie jar

**What.** `apps.rs:35` builds every application window with `.incognito(true)` and no profile name or data directory. `workspace/views.rs:633-634` does the same for every plugin view. wry passes this as `SetIsInPrivateModeEnabled(true)` with no `SetProfileName` (wry `webview2/mod.rs:423-427`), in the one environment that every Tauri webview uses. WebView2 keeps one InPrivate session per profile, shared by all its InPrivate webviews and discarded only when the last one closes. Every tunnel and every plugin view is served on `127.0.0.1`. Cookies ignore the port (RFC 6265 §8.5), and `SameSite` treats all of them as the same site. So:

- application B's **server** receives the cookies set by application A, including `HttpOnly` and `SameSite=Strict` session cookies, even when A runs on another server;
- any application or plugin-view **page** can read A's non-`HttpOnly` cookies with `document.cookie`, and can write cookies that A will receive (cookie tossing or session fixation);
- this lasts as long as any InPrivate webview is open, so closing A's window does not clear it while a plugin view or another app is open.

The F17 contract also asked for "a separate data directory". The app windows share the main window's environment and data folder; only the InPrivate flag separates them.

**Evidence.** From `run1-with-other-inprivate.txt` (window A already closed, one other InPrivate webview open):

```
SERVER A GET /favicon.ico HTTP/1.1 received Cookie: httpOnlyA=secret; visibleA=1
PAGE A:visibleA=1
SERVER B GET / HTTP/1.1 received Cookie: httpOnlyA=secret; visibleA=1
PAGE B:visibleA=1
```

With `NO_KEEP=1` (`run2-no-other-inprivate.txt`), B received no cookie and saw an empty `document.cookie`. The session is shared exactly while another InPrivate webview is alive.

**Scenario.** The owner has the Updates plugin's view open, or any second app window. They open Grafana on lab-server-2 and sign in, then close it. Later they open an app on lab-server-3, which is compromised or runs a hostile container. That app's first request carries Grafana's session cookie to lab-server-3. Even without a second server, a plugin view's page can read or plant cookies for the owner's remote apps.

**Recommended fix.** Give each application window its own cookie jar, and keep plugin views out of it:

- Best: one WebView2 profile per tunnel. Tauri 2.12 has no per-webview profile option, so either set it through wry's `PlatformSpecificWebViewAttributes::profile_name` via `WebviewWindowBuilder::with_webview` or patch the builder, or give each app window its own `data_directory` (a fresh temporary folder per tunnel, deleted on close). The data directory costs a browser process per window but also meets F17's "separate data directory".
- If that is not possible now, at least give app windows and plugin views different profiles. Then, on every tunnel close, clear the InPrivate profile's cookies through `ICoreWebView2_13::Profile().CookieManager().DeleteAllCookies()` or `DeleteCookiesWithDomainAndPath`. Note that this does not stop two apps open at the same time from seeing each other's cookies.
- Add a native check: an app on tunnel A sets an `HttpOnly` cookie, and the fixture app behind tunnel B must not receive it, both concurrently and after A closes while a plugin view is open.
- Fix the module comment in `apps.rs:4-6`.

### 2. Medium — The readiness check accepts any listener on the reserved port

**What.** `ephemeral_port()` (`tunnel.rs:323-330`) binds `127.0.0.1:0`, reads the port and releases it. OpenSSH binds that port only after it connects and authenticates, which takes hundreds of milliseconds. `wait_ready()` (`tunnel.rs:387-405`) declares the tunnel ready as soon as *any* connect to the port succeeds while the child is still alive. The comment at `tunnel.rs:395-396` says "A listener can only be OpenSSH's". That is not true: during authentication the child is alive, and another local process can hold the port.

**Scenario.** A process of any local user listens on `127.0.0.1` and binds each port the moment it becomes free, or simply binds ports ahead of the allocator. `wait_ready` connects to that process and returns `Ok`. `tunnel_open` then opens the window on `http://127.0.0.1:<port>/`. The window loads the impostor's page under InfraWerf's title (`<server> · localhost:<port> — InfraWerf`), and with finding 1 it sends the impostor every `127.0.0.1` cookie in the shared jar. OpenSSH then fails to bind and exits (`ExitOnForwardFailure`), and the reaper closes the window within about 250 ms. The cookies have already been sent by then. Loopback ports on Windows are shared by all user sessions.

I could not check whether Win32-OpenSSH binds with `SO_EXCLUSIVEADDRUSE`. If it does not, a process of the same user could also take over the port after OpenSSH binds it.

**Recommended fix.**

- Before declaring ready, confirm that the listener on `127.0.0.1:<port>` belongs to the child's PID: `GetExtendedTcpTable(TCP_TABLE_OWNER_PID_LISTENER)`, matching `dwOwningPid == child.id()`.
- Also check that the child is still alive *after* the window's first load, or re-check the owner PID in the reaper.
- Correct the comment.

### 3. Low — A `Tunnel` setting in the SSH config is neither refused nor overridden

**What.** The tunnel command omits `ClearAllForwardings` (`ssh.rs:161-163`, `base_command(true)`), and `configured_forwards()` (`ssh.rs:364-369`) checks only `localforward`, `remoteforward` and `dynamicforward`. `ClearAllForwardings` also resets tun forwarding. My `-G` check showed `tunnel point-to-point` without it and `tunnel false` with it. So an alias whose config sets `Tunnel yes|point-to-point|ethernet` makes the tunnel child request a `tun@openssh.com` channel, which no other path does.

**Scenario.** It fails closed today: Win32-OpenSSH cannot open a local tun device, sshd's `PermitTunnel` defaults to `no`, and `ExitOnForwardFailure=yes` makes either failure fatal. It is still an unreviewed forwarding type that the D051 boundary excludes.

**Recommended fix.** Add `-o Tunnel=no` to the tunnel command; the command-line value wins. Also treat a `tunnel` value other than `false` in `-G` output as `Denied`, and extend `configured_forwards_and_bad_inputs_are_refused` with a `Tunnel yes` case.

### 4. Low — The `-G` forward check resolves a different command line, with no timeout

**What.** `tunnel_command` resolves `ssh <base options> -G -- <alias>` (`ssh.rs:315-326`). The command that runs adds `-N`, `-l`, `-p`, `-o Hostname=…`, `ExitOnForwardFailure`, `GatewayPorts` and `-L` (`ssh.rs:329-358`). `Match` blocks are evaluated again when ssh actually runs. Any criterion that differs between the two invocations could add a forward that `-G` did not show. Examples: `Match exec` with changing output, or, from OpenSSH 10.0, `Match sessiontype none` (`-N`) and `Match command`. The installed 9.5p2 client has neither of the latter, so I know of no working bypass today. The resolve also uses `.output()` with no execution-context timeout (unlike `verify` and `sftp_command`), so a `Match exec` that hangs blocks a worker thread.

**Recommended fix.**

- Resolve the exact argv that will run, with `-G` inserted. `-G` prints the command-line `-L` too. Require exactly one `localforward` equal to `127.0.0.1:<port> [<dest>]:<rport>` (or OpenSSH's printed form of it), no `remoteforward` or `dynamicforward`, `tunnel false`, `gatewayports no` and `exitonforwardfailure yes`.
- Run the resolve through `capture(…, context)` like the other paths.

### 5. Low — Specific-address destinations are whatever the server reports

**What.** `open_tunnel` (`tunnels.rs:45-59`) accepts a `remote_host` that the latest discovery listed for that server, endpoint and port. Discovery comes from the server: the fixed script reports `ss` local addresses, and `parse_discovery` (`tunnel.rs:247-257`) accepts any unicast IP through `destination_ip` (`tunnel.rs:77-80`). A hostile or compromised server can therefore "discover" `10.0.0.5:80`, another LAN host's admin page, or `169.254.169.254:80`, and the owner's click opens a forward to that host through the server.

**Scenario.** The server can reach those hosts anyway, and the dropdown shows the address, so the gain for an attacker is small. But it widens F17's "server's own loopback, initially" to "any address the server claims as its own". The discovery check authorises an address; it does not prove the server actually owns it.

**Recommended fix.** Accept it as designed and say so in F17. Or narrow it: reject link-local and metadata ranges (`169.254.0.0/16`, `fe80::/10`) in `destination_ip`, and show "address reported by the server" in the tile. Optionally cross-check the address against the server's own interface list from inventory.

### 6. Low — Application windows have no download or permission policy

**What.** `open_window` (`apps.rs:28-39`) sets no `on_download` and no permission-request handler. WebView2's defaults apply: a page can start downloads that land in the user's Downloads folder, and it can trigger WebView2's own permission prompts (camera, microphone, notifications, clipboard read, geolocation) under an InfraWerf-titled window. Plugin views deny downloads (`views.rs` `.on_download(|_, _| false)`).

**Recommended fix.** Decide whether downloads are wanted: many dashboards export files, so perhaps allow with a visible prompt, or deny. Then set `on_download` explicitly. Deny permission requests by default through `ICoreWebView2::add_PermissionRequested` via `with_webview`.

### 7. Low — Only the top-level frame is held to the tunnel origin

**What.** `.on_navigation` (`apps.rs:38`) maps to WebView2 `NavigationStarting`, which fires for the main frame and its redirects only (wry `webview2/mod.rs:755-770`). Subframes (`FrameNavigationStarting`), `fetch`/XHR, `<img>`, WebSocket and WebRTC are not restricted. A remote page can frame or contact any origin on the internet, any other tunnel, and other loopback services on this PC. It can also frame `http://tauri.localhost/`; IPC from there is still refused (finding 11). Combined with finding 1, this is how a page sends cookies it can read to the outside.

**Recommended fix.** Correct the wording in T035-progress and the module comment ("top-level navigation is limited to the tunnel origin"). Optionally add a `WebResourceRequested` filter on the app webview that refuses requests to `tauri.localhost`, `ipc.localhost` and `asset.localhost`, and to other loopback ports. Consider `--force-webrtc-ip-handling-policy` as for T047 finding 1.

### 8. Low — The child joins the job only after it starts

**What.** `TunnelProcess::start` spawns ssh (`tunnel.rs:352-354`) and then calls `job::assign` (`tunnel.rs:355-359`). If InfraWerf crashes or is killed between the two, the ssh child is not in the kill-on-close job. It keeps running with `-N` (`ServerAliveInterval` keeps it alive) and opens the listener after authentication. The window is microseconds wide, but it is the one exit route the job object does not cover.

**Recommended fix.** Create the child suspended (`CREATE_SUSPENDED` in `creation_flags`), assign it, then resume its main thread. Alternatively, use `PROC_THREAD_ATTRIBUTE_JOB_LIST`, or put InfraWerf itself in the job at start so that children inherit it.

### 9. Info — The PIN's unlock lapsing does not end tunnels

`pin_lock` (`lib.rs:416-428`) closes all app windows on an explicit Lock while a PIN is set. The 5-minute unlock (`pin.rs` `UNLOCK_FOR`) lapsing does not, and neither does it close Files sessions, so this is consistent. T035-progress still says tunnels "are not tied to" Lock. That is out of date: they now end on an explicit Lock. Update the record, and decide whether a lapse should also end them.

### 10. Info — Discovery favicons are decoded in the main webview

`icon_data_url` (`tunnel.rs:191-217`) checks only the magic bytes. `ui/remote-apps.tsx:120` renders the result in the main webview, which holds IPC. Image decoders are a classic renderer attack surface, and the bytes are server-chosen. The 6 KiB cap and type check are reasonable. For defence in depth, consider re-encoding icons in Rust (for example with the `image` crate to a fixed-size PNG), or rendering them only in an unprivileged context.

### 11. Info — IPC isolation confirmed by reading

- `capabilities/default.json` grants `core:default` and `core:window:allow-close` to the webview `main` only (`"windows": []`). An `app-*` webview matches no capability, so Tauri's ACL refuses core plugin commands, including `plugin:event|listen` and `emit`.
- `local_desktop` (`lib.rs:291-310`) requires the webview *and* window labels `main` and a bundled URL. All 7 tunnel and app commands in `apps.rs` call it first, and the app windows' label is `app-<id>`.
- Tauri's `is_local_url` cannot treat `http://127.0.0.1:<port>` as local. The release URL is `http://tauri.localhost`, and `devUrl` is `http://localhost:1420`, whose host differs.
- No new window can open: `open_window` sets no `on_new_window`, and wry then marks every `NewWindowRequested` handled without creating a window (wry `webview2/mod.rs:782-866`).
- Top-level navigation and redirects to another origin, `data:` and `about:` are refused (opaque origins differ). `blob:` of the same origin is allowed and harmless.
- InfraWerf emits only to `main_webview()`.
- Application windows are destroyed when their tunnel is reaped (child exit, expiry, lifecycle or endpoint change; 250 ms tick, `lib.rs:1533`), closed, closed all, locked, or when a plugin change ends pack tunnels. The main window's destruction ends all tunnels and exits.

### 12. Info — The window title says `localhost` for specific-address apps

`apps.rs:29-32` always titles the window `… · localhost:<port>`, even when the forward goes to a discovered address such as `192.0.2.12`. `TunnelInfo` does not carry the destination. Add it and show it.

## Claims in T035-progress.md

**Confirmed by reading or by test:**

- `-N -L 127.0.0.1:<ephemeral>:<localhost|IP>:<port>` with BatchMode, strict host keys, no agent/X11, no multiplexing, publickey only, `ExitOnForwardFailure=yes`, `GatewayPorts=no`. `ClearAllForwardings` is omitted only for this command. Aliases with Local/Remote/Dynamic forwards in config are refused. (Gaps: findings 3 and 4.)
- Kill-on-close job object; 4-hour absolute lifetime; at most 8 tunnels, rechecked under the lock before insert; path validation.
- Strict SSH verification (`Verified` only) before every tunnel; endpoint recheck after start; reaping on child exit, expiry, archive/offline/lifecycle and endpoint change.
- `tunnel_*` commands are main-window only; app windows have no capability grant; the close guard applies to the main window only; closing the main window ends all tunnels and exits.
- Discovery: a fixed script over a verified, host-pinned session; strictly parsed (header, `END`, nine tab fields, port range, process charset, control characters stripped, titles cut to 120 characters, at most 64 apps, sizes bounded). A hostile server's output can at most produce wrong dropdown entries, plus finding 5.
- Specific addresses are refused unless the latest discovery for the same endpoint listed that address and port.
- Pack apps (`open_pack_app`): each capability is decided per call against the reviewed manifest (`ChangedSinceReview` refused). The destination is fixed to `localhost` and the path is checked by the same `valid_path`. They then go through the same `open_tunnel` with every check above, and tunnels are ended when plugin permissions change. They get exactly the owner path's checks, and nothing extra.
- Nothing alters OpenSSH trust: no `known_hosts` or config writes on this path.

**False:** "InPrivate (no cookies or storage survive it)" (finding 1); "A listener can only be OpenSSH's" (finding 2, code comment).

**Could not check (native, not run in this review):**

- the LAN-address reachability test;
- the fixture's count of direct-tcpip and remote forwards;
- `invoke('map_state')` being denied in a live window;
- the WM_CLOSE, archive and quit listener scans;
- whether Win32-OpenSSH binds with `SO_EXCLUSIVEADDRUSE`;
- real 4-hour expiry, and expiry across sleep (`Instant` vs suspend);
- the discovery runs on lab-server-2 and lab-server-3.

The code is consistent with all of these.
