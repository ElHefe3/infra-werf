//! The plugin store owned by the workspace (S22/F36, T085–T086).
//!
//! Catalogs are fetched outside the store lock and saved with the outcome
//! of their checks. Installing goes through today's install path with the
//! entry's hash and the catalog's key, plus the entry check; an update goes
//! through today's reviewed update, and only when the installed version was
//! signed by the same key.
use super::*;
use atlas_core::catalog::{self, StoreState};
use atlas_core::plugin_install::{
    InstallProblem, InstallProblemCode, InstallReport, InstallRequest, InstallSource,
    UpdatePreview, prepare, public_key,
};
use std::sync::atomic::{AtomicBool, Ordering};

/// A scheduled check is looked for at most once a minute.
const SCHEDULE_POLL: Duration = Duration::from_secs(60);
static CHECKING: AtomicBool = AtomicBool::new(false);
static LAST_POLL: Mutex<Option<Instant>> = Mutex::new(None);

impl Workspace {
    pub fn store_state(&self) -> Result<StoreState, AtlasError> {
        let directory = self.plugins_directory();
        self.with_store(|store| store.store_state(&directory))
    }

    /// Adds a catalog by its address and the author's public key. Nothing
    /// is fetched until the owner presses Refresh.
    pub fn store_add_source(
        &self,
        url: &str,
        key: &str,
    ) -> Result<Result<StoreState, InstallProblem>, AtlasError> {
        match self.with_store(|store| store.store_add_source(url, key))? {
            Ok(_) => Ok(Ok(self.store_state()?)),
            Err(problem) => Ok(Err(problem)),
        }
    }

    pub fn store_remove_source(&self, id: &str) -> Result<StoreState, AtlasError> {
        self.with_store(|store| store.store_remove_source(id))?;
        self.store_state()
    }

    /// Fetches one catalog, or every catalog with `None` (Check for
    /// updates). Each fetch is checked, saved and logged on its own.
    pub fn store_refresh(
        &self,
        id: Option<&str>,
        scheduled: bool,
    ) -> Result<StoreState, AtlasError> {
        let sources = self.with_store(|store| store.store_sources())?;
        let chosen: Vec<_> = sources
            .into_iter()
            .filter(|source| id.is_none_or(|id| source.id == id))
            .collect();
        if id.is_some() && chosen.is_empty() {
            return Err(AtlasError::new(ErrorCode::NotFound));
        }
        for source in chosen {
            let fetched = catalog::fetch_catalog(&source.url, &source.key);
            self.with_store(|store| store.store_save_fetch(&source, &fetched, scheduled))?;
        }
        if id.is_none() {
            self.with_store(|store| store.store_checked())?;
        }
        self.store_state()
    }

    /// Installs a plugin from a catalog as last fetched. It arrives
    /// switched off, like any other install.
    pub fn store_install(
        &self,
        source_id: &str,
        plugin: &str,
    ) -> Result<InstallReport, AtlasError> {
        let directory = self.plugins_directory();
        let (source, entry) = self
            .with_store(|store| store.store_entry(source_id, plugin))?
            .ok_or_else(|| AtlasError::new(ErrorCode::NotFound))?;
        if entry.api_version > atlas_core::plugin::PLUGIN_API_VERSION {
            return Ok(InstallReport::refused(InstallProblem::new(
                InstallProblemCode::InvalidManifest,
                format!(
                    "{} {} needs plugin API {}; this InfraWerf supports up to {}. Update InfraWerf first.",
                    entry.name,
                    entry.version,
                    entry.api_version,
                    atlas_core::plugin::PLUGIN_API_VERSION
                ),
            )));
        }
        let request = InstallRequest {
            source: InstallSource::Address {
                url: entry.archive.clone(),
            },
            expected_sha256: Some(entry.archive_sha256.clone()),
            public_key: Some(source.key.clone()),
        };
        let prepared = match prepare(&request) {
            Ok(prepared) => prepared,
            Err(problem) => return Ok(InstallReport::refused(problem)),
        };
        if let Err(problem) = catalog::check_entry(&prepared, &entry) {
            return Ok(InstallReport::refused(problem));
        }
        self.with_store(|store| {
            let report = store.plugin_publish(&directory, &prepared)?;
            if report.problem.is_none() {
                store.store_record_origin(&entry.id, &source)?;
            }
            Ok(report)
        })
    }

    /// Checks the catalog's newer version of an installed plugin and shows
    /// what it changes, through the reviewed update (T046). Refused unless
    /// the installed version was signed by this catalog's key.
    pub fn store_update_check(
        &self,
        source_id: &str,
        plugin: &str,
    ) -> Result<UpdatePreview, AtlasError> {
        let name = self
            .plugins_state()?
            .plugins
            .into_iter()
            .find(|p| p.id == plugin)
            .map(|p| p.name)
            .ok_or_else(|| AtlasError::new(ErrorCode::NotFound))?;
        let (source, entry) = self
            .with_store(|store| store.store_entry(source_id, plugin))?
            .ok_or_else(|| AtlasError::new(ErrorCode::NotFound))?;
        let key_id = public_key(&source.key)
            .map(|(_, id)| id)
            .map_err(|_| AtlasError::new(ErrorCode::InvalidInput))?;
        let signer = self.with_store(|store| store.store_signer(plugin))?;
        if signer.as_deref() != Some(key_id.as_str()) {
            let installed = signer
                .map_or("was installed without a signature check".to_owned(), |id| {
                    format!("was signed by key {id}")
                });
            return Ok(UpdatePreview::refused(
                plugin,
                &name,
                InstallProblem::new(
                    InstallProblemCode::DifferentSigner,
                    format!(
                        "The installed version {installed}; this catalog's key is {key_id}. An update from the store must be signed by the same key. You can still update it by hand from its page."
                    ),
                ),
            ));
        }
        let request = InstallRequest {
            source: InstallSource::Address {
                url: entry.archive.clone(),
            },
            expected_sha256: Some(entry.archive_sha256.clone()),
            public_key: Some(source.key.clone()),
        };
        let prepared = match prepare(&request) {
            Ok(prepared) => prepared,
            Err(problem) => return Ok(UpdatePreview::refused(plugin, &name, problem)),
        };
        if let Err(problem) = catalog::check_entry(&prepared, &entry) {
            return Ok(UpdatePreview::refused(plugin, &name, problem));
        }
        self.plugin_update_preview(plugin, name, prepared)
    }

    /// Sets the update-check schedule (T086); `None` is off.
    pub fn store_set_schedule(&self, hours: Option<u32>) -> Result<StoreState, AtlasError> {
        self.with_store(|store| store.store_set_schedule(hours))?;
        self.store_state()
    }

    /// Called from the background loop. When the owner switched scheduled
    /// checks on and one is due, every catalog is fetched on its own thread.
    pub fn tick_store(self: &Arc<Self>) {
        {
            let Ok(mut last) = LAST_POLL.lock() else {
                return;
            };
            if last.is_some_and(|at| at.elapsed() < SCHEDULE_POLL) {
                return;
            }
            *last = Some(Instant::now());
        }
        if CHECKING.swap(true, Ordering::SeqCst) {
            return;
        }
        // Admitted before the check is marked started: while InfraWerf is
        // busy closing, a due check stays due for the next poll instead of
        // being skipped for a whole interval.
        let Ok(admission) = self.begin_as(WorkKind::Request) else {
            CHECKING.store(false, Ordering::SeqCst);
            return;
        };
        let due = self
            .with_store(|store| store.store_check_due())
            .unwrap_or(false);
        if !due {
            CHECKING.store(false, Ordering::SeqCst);
            return;
        }
        let workspace = self.clone();
        let started = thread::Builder::new()
            .name("infra-store-check".into())
            .spawn(move || {
                let _admission = admission;
                let _ = workspace.store_refresh(None, true);
                CHECKING.store(false, Ordering::SeqCst);
            });
        if started.is_err() {
            CHECKING.store(false, Ordering::SeqCst);
        }
    }
}
