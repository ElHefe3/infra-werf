//! Remote application windows (F17/T035).
//!
//! Each tunnel gets its own top-level window labelled `app-<tunnel id>`. The
//! window loads only the loopback tunnel origin, runs InPrivate (no cookies
//! or storage survive it), has no capability grant and fails the main-window
//! check in `local_desktop`, so remote pages cannot invoke InfraWerf commands.
use crate::{Workspace, local_desktop};
use atlas_core::{
    tunnel::{AppDiscovery, TunnelInfo, TunnelRequest},
    *,
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

pub const PREFIX: &str = "app-";
pub const CHANGED: &str = "atlas-tunnels-changed";

fn label(tunnel_id: &str) -> String {
    format!("{PREFIX}{tunnel_id}")
}

fn is_web_url(url: &tauri::Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

fn stays_on_tunnel_origin(target: &tauri::Url, origin: &tauri::Url) -> bool {
    is_web_url(target) && target.origin() == origin.origin()
}

#[cfg(test)]
mod tests {
    use super::stays_on_tunnel_origin;

    #[test]
    fn only_same_origin_web_navigation_is_allowed() {
        for (base, accepted) in [
            ("http://127.0.0.1:43210/", "http://127.0.0.1:43210/settings"),
            (
                "https://127.0.0.1:43210/",
                "https://127.0.0.1:43210/settings",
            ),
        ] {
            let origin = base.parse().unwrap();
            assert!(stays_on_tunnel_origin(&accepted.parse().unwrap(), &origin));
            for rejected in [
                "http://127.0.0.1:43211/",
                "https://127.0.0.1:43211/",
                "file:///tmp/example.html",
                "about:blank",
            ] {
                assert!(!stays_on_tunnel_origin(&rejected.parse().unwrap(), &origin));
            }
        }
        let http = "http://127.0.0.1:43210/".parse().unwrap();
        let https = "https://127.0.0.1:43210/".parse().unwrap();
        assert!(!stays_on_tunnel_origin(&https, &http));
    }
}

fn open_window(app: &AppHandle, info: &TunnelInfo) -> Result<(), AtlasError> {
    let url: tauri::Url = info
        .url
        .parse()
        .map_err(|_| AtlasError::new(ErrorCode::InvalidInput))?;
    if !is_web_url(&url) {
        return Err(AtlasError::new(ErrorCode::InvalidInput));
    }
    let tunnel_url = url.clone();
    WebviewWindowBuilder::new(app, label(&info.tunnel_id), WebviewUrl::External(url))
        .title(format!(
            "{} · localhost:{} — InfraWerf",
            info.server_name, info.remote_port
        ))
        .inner_size(1200.0, 800.0)
        .min_inner_size(480.0, 360.0)
        .incognito(true)
        // Stay on the tunnel origin; other destinations would leave the
        // reviewed forward (and could be any site).
        .on_navigation(move |target| stays_on_tunnel_origin(target, &tunnel_url))
        .build()
        .map(|_| ())
        .map_err(|_| AtlasError::new(ErrorCode::IoFailure))
}

pub fn close_window(app: &AppHandle, tunnel_id: &str) {
    if let Some(window) = app.get_webview_window(&label(tunnel_id)) {
        let _ = window.destroy();
    }
}

#[tauri::command]
pub async fn tunnel_open(
    window: tauri::Webview,
    app: AppHandle,
    workspace: State<'_, Arc<Workspace>>,
    server_id: ServerId,
    request: TunnelRequest,
) -> Result<TunnelInfo, AtlasError> {
    local_desktop(&window)?;
    workspace.require_extension(atlas_core::extensions::REMOTE_APPS_OWNER)?;
    workspace.require_pin()?;
    let workspace = workspace.inner().clone();
    let opened = workspace.clone();
    let info =
        tauri::async_runtime::spawn_blocking(move || opened.open_tunnel(&server_id, request))
            .await
            .map_err(|_| AtlasError::new(ErrorCode::IoFailure))??;
    if let Err(error) = open_window(&app, &info) {
        let _ = workspace.close_tunnel(&info.tunnel_id);
        return Err(error);
    }
    let _ = app.emit_to(crate::main_webview(), CHANGED, ());
    Ok(info)
}

/// Opens an application a plugin pack names, in the same isolated window
/// through the same loopback tunnel (F21/T044). The interface sends only
/// which application; the port and path come from the reviewed manifest.
#[tauri::command]
pub async fn pack_app_open(
    window: tauri::Webview,
    app: AppHandle,
    workspace: State<'_, Arc<Workspace>>,
    server_id: ServerId,
    plugin_id: String,
    contribution_id: String,
) -> Result<TunnelInfo, AtlasError> {
    local_desktop(&window)?;
    workspace.require_extension(atlas_core::extensions::REMOTE_APPS_OWNER)?;
    workspace.require_pin()?;
    let workspace = workspace.inner().clone();
    let opened = workspace.clone();
    let info = tauri::async_runtime::spawn_blocking(move || {
        opened.open_pack_app(&server_id, &plugin_id, &contribution_id)
    })
    .await
    .map_err(|_| AtlasError::new(ErrorCode::IoFailure))??;
    if let Err(error) = open_window(&app, &info) {
        let _ = workspace.close_tunnel(&info.tunnel_id);
        return Err(error);
    }
    let _ = app.emit_to(crate::main_webview(), CHANGED, ());
    Ok(info)
}

#[tauri::command]
pub async fn tunnel_discover(
    window: tauri::Webview,
    workspace: State<'_, Arc<Workspace>>,
    server_id: ServerId,
) -> Result<AppDiscovery, AtlasError> {
    local_desktop(&window)?;
    workspace.require_extension(atlas_core::extensions::REMOTE_APPS_OWNER)?;
    let workspace = workspace.inner().clone();
    tauri::async_runtime::spawn_blocking(move || workspace.discover_applications(&server_id))
        .await
        .map_err(|_| AtlasError::new(ErrorCode::IoFailure))?
}

#[tauri::command]
pub fn tunnel_close(
    window: tauri::Webview,
    app: AppHandle,
    workspace: State<'_, Arc<Workspace>>,
    tunnel_id: String,
) -> Result<(), AtlasError> {
    local_desktop(&window)?;
    workspace.require_extension(atlas_core::extensions::REMOTE_APPS_OWNER)?;
    workspace.close_tunnel(&tunnel_id)?;
    close_window(&app, &tunnel_id);
    let _ = app.emit_to(crate::main_webview(), CHANGED, ());
    Ok(())
}

#[tauri::command]
pub fn tunnel_close_all(
    window: tauri::Webview,
    app: AppHandle,
    workspace: State<'_, Arc<Workspace>>,
) -> Result<(), AtlasError> {
    local_desktop(&window)?;
    workspace.require_extension(atlas_core::extensions::REMOTE_APPS_OWNER)?;
    close_all_windows(&app, &workspace);
    Ok(())
}

/// Closes every tunnel and its application window.
pub fn close_all_windows(app: &AppHandle, workspace: &Workspace) {
    for id in workspace.close_all_tunnels() {
        close_window(app, &id);
    }
    let _ = app.emit_to(crate::main_webview(), CHANGED, ());
}

#[tauri::command]
pub fn tunnel_list(
    window: tauri::Webview,
    workspace: State<'_, Arc<Workspace>>,
) -> Result<Vec<TunnelInfo>, AtlasError> {
    local_desktop(&window)?;
    workspace.require_extension(atlas_core::extensions::REMOTE_APPS_OWNER)?;
    workspace.tunnels()
}

#[tauri::command]
pub fn tunnel_focus(
    window: tauri::Webview,
    app: AppHandle,
    workspace: State<'_, Arc<Workspace>>,
    tunnel_id: String,
) -> Result<(), AtlasError> {
    local_desktop(&window)?;
    workspace.require_extension(atlas_core::extensions::REMOTE_APPS_OWNER)?;
    let target = app
        .get_webview_window(&label(&tunnel_id))
        .ok_or_else(|| AtlasError::new(ErrorCode::NotFound))?;
    let _ = target.unminimize();
    let _ = target.show();
    target
        .set_focus()
        .map_err(|_| AtlasError::new(ErrorCode::IoFailure))
}

/// Window lifecycle: a destroyed app window ends its tunnel. The main window
/// is InfraWerf itself: once its close was accepted, end every tunnel and exit
/// even while application windows are still open (otherwise they would keep
/// the process alive without the workspace).
pub fn window_destroyed(window: &tauri::Window) {
    let app = window.app_handle();
    let Some(workspace) = app.try_state::<Arc<Workspace>>() else {
        return;
    };
    if let Some(id) = window.label().strip_prefix(PREFIX) {
        let _ = workspace.close_tunnel(id);
        let _ = app.emit_to(crate::main_webview(), CHANGED, ());
    } else if window.label() == "main" {
        // Dropping the entries kills and reaps each OpenSSH child.
        let _ = workspace.close_all_tunnels();
        app.exit(0);
    }
}

/// Periodic reaping from the background tick.
pub fn reap(app: &AppHandle, workspace: &Workspace) {
    let ended = workspace.reap_tunnels();
    for id in &ended {
        close_window(app, id);
    }
    if !ended.is_empty() {
        let _ = app.emit_to(crate::main_webview(), CHANGED, ());
    }
}
