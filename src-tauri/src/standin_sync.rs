//! The stand-in sync server for native test builds (T074).
//!
//! Only a build with the `standin-sync` feature has one. The commands exist
//! in every build so the handler list stays the same; without the feature
//! they answer `not_found` and touch nothing.
use crate::workspace::Workspace;
use atlas_core::sync::SyncStatus;
use atlas_core::{AtlasError, ErrorCode};
use serde::Deserialize;

/// Another person's value already on the stand-in server.
#[derive(Debug, Deserialize)]
#[cfg_attr(not(feature = "standin-sync"), allow(dead_code))]
pub struct Hold {
    pub key: String,
    pub value: atlas_core::settings::SettingValue,
    pub locked: bool,
}

#[cfg(feature = "standin-sync")]
mod enabled {
    use atlas_core::sync::StandInServer;
    use std::sync::{Mutex, OnceLock};

    pub const NAME: &str = "stand-in server";

    pub fn server() -> &'static Mutex<StandInServer> {
        static SERVER: OnceLock<Mutex<StandInServer>> = OnceLock::new();
        SERVER.get_or_init(|| Mutex::new(StandInServer::default()))
    }
}

/// Attaches the stand-in, switches it on or off, sets the keys it refuses,
/// and optionally places another person's value on it.
#[allow(unused_variables)]
pub fn configure(
    workspace: &Workspace,
    online: bool,
    refuse: Vec<String>,
    hold: Option<Hold>,
) -> Result<SyncStatus, AtlasError> {
    #[cfg(feature = "standin-sync")]
    {
        let mut server = enabled::server()
            .lock()
            .map_err(|_| AtlasError::new(ErrorCode::IoFailure))?;
        server.online = online;
        server.refuse_keys = refuse;
        if let Some(hold) = hold {
            server.hold(&hold.key, hold.value, hold.locked);
        }
        return workspace.with_store(|store| {
            store.sync_attach(Some(enabled::NAME))?;
            store.sync_status()
        });
    }
    #[cfg(not(feature = "standin-sync"))]
    Err(AtlasError::new(ErrorCode::NotFound))
}

/// Offers every queued change to the stand-in.
#[allow(unused_variables)]
pub fn pass(workspace: &Workspace) -> Result<SyncStatus, AtlasError> {
    #[cfg(feature = "standin-sync")]
    {
        let mut server = enabled::server()
            .lock()
            .map_err(|_| AtlasError::new(ErrorCode::IoFailure))?;
        return workspace
            .with_store(|store| store.sync_pass(atlas_core::settings::BUILT_IN, &mut *server));
    }
    #[cfg(not(feature = "standin-sync"))]
    Err(AtlasError::new(ErrorCode::NotFound))
}
