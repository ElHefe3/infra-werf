//! The plugin store: signed catalogs the owner chose (S22/F36, T085–T086).
//!
//! A catalog is one `index.json` with a minisign signature beside it
//! (`index.json.minisig`). The owner adds a catalog's address and public key
//! once; the first-party catalog and its key are built in (owner decision
//! D077-2). A catalog is fetched only when the owner presses Refresh or Check
//! for updates, or on the schedule the owner set (off by default, D077-3),
//! and every fetch is written to the plugin activity log.
//!
//! Installing from a catalog is today's install from an `https://` address
//! with the entry's SHA-256 as the expected hash and the catalog's key as the
//! author's key, plus one more check: the plugin's manifest must be the one
//! the entry listed, with the same hash, ID, version, capabilities and
//! commands. The plugin then arrives switched off, exactly as a hand-installed
//! one. A plugin from a catalog other than the built-in one may be enabled
//! only Read-only the first time (D077-4).
use crate::extensions::Capability;
use crate::plugin::{MANIFEST_FILE, PLUGIN_API_VERSION, PluginManifest};
use crate::plugin_host::{ActivityOutcome, name, record};
use crate::plugin_install::{
    InstallProblem, InstallProblemCode as Code, Prepared, agent, fetch, https_address, public_key,
    sha256_hex, verify_signature,
};
use crate::store::{Store, sql_error};
use crate::{AtlasError, CONTRACT_VERSION, ErrorCode};
use chrono::Utc;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use ts_rs::{Config, TS};

/// The catalog format this InfraWerf reads.
pub const CATALOG_VERSION: u32 = 1;
/// Largest catalog accepted.
pub const MAX_CATALOG_BYTES: u64 = 1024 * 1024;
/// Most plugins in one catalog.
pub const MAX_CATALOG_ENTRIES: usize = 200;
/// Most catalogs the owner may add.
pub const MAX_SOURCES: usize = 16;
/// The built-in catalog's ID.
pub const FIRST_PARTY_SOURCE: &str = "first-party";
/// Where the first-party catalog is published (D077-1: the public
/// `infrawerf-plugins` repository).
pub const FIRST_PARTY_URL: &str =
    "https://raw.githubusercontent.com/ElHefe3/infrawerf-plugins/main/catalog/index.json";
/// The first-party public key, built in by the owner's decision (D077-2):
/// minisign key 9D28377ACDE25041, also published as
/// `catalog/first-party.pub` in `infrawerf-plugins`. `None` would build in
/// no catalog.
pub const FIRST_PARTY_KEY: Option<&str> =
    Some("RWRBUOLNejconapEs//LSZy/Iva0MB3q/pIb8I7A6qAw9Ad8tDirx6kj");
/// For tests only: `<address>|<path to a public key file>` replaces the
/// built-in catalog, as `ATLAS_PLUGIN_TEST_CA` adds a test certificate.
pub const FIRST_PARTY_TEST_ENV: &str = "ATLAS_FIRST_PARTY_CATALOG";
/// The schedules the owner may choose for update checks (T086), in hours.
pub const CHECK_INTERVALS: [u32; 3] = [6, 24, 168];

/// Owner actions in the plugin activity log.
pub const ACTION_ADD_SOURCE: &str = "add_catalog";
pub const ACTION_REMOVE_SOURCE: &str = "remove_catalog";
pub const ACTION_FETCH: &str = "fetch_catalog";
pub const ACTION_CHECK_SCHEDULE: &str = "set_update_checks";
/// The name the store's entries carry in the activity log.
pub const STORE_LOG_NAME: &str = "Plugin store";

/// A command a plugin runs, as its catalog entry lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct CatalogCommand {
    /// The contribution that runs it.
    pub id: String,
    pub argv: Vec<String>,
}

/// One plugin in a catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    /// The plugin API version it needs; this InfraWerf supports up to
    /// `PLUGIN_API_VERSION`.
    pub api_version: u32,
    pub author: String,
    pub license: String,
    pub capabilities: Vec<Capability>,
    pub commands: Vec<CatalogCommand>,
    /// The archive's `https://` address; its signature is the same address
    /// with `.minisig` added.
    pub archive: String,
    pub archive_sha256: String,
    /// SHA-256 of the plugin's `infrawerf-plugin.json`.
    pub manifest_sha256: String,
    /// The minisign key ID that signed the archive: the catalog's own key.
    pub key_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub catalog_version: u32,
    pub name: String,
    pub plugins: Vec<CatalogEntry>,
}

fn invalid(message: impl Into<String>) -> InstallProblem {
    InstallProblem::new(Code::CatalogInvalid, message)
}
fn mismatch(message: impl Into<String>) -> InstallProblem {
    InstallProblem::new(Code::CatalogMismatch, message)
}

fn plain(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control)
}
fn sha(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn archive_name(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    [".zip", ".tar.gz", ".tgz"]
        .iter()
        .any(|end| path.ends_with(end))
}

/// Reads a catalog whose signature was already checked with the key
/// `key_id`. Every entry must be signed by that same key.
pub fn parse(bytes: &[u8], key_id: &str) -> Result<Catalog, InstallProblem> {
    let catalog: Catalog = serde_json::from_slice(bytes)
        .map_err(|error| invalid(format!("It is not a catalog InfraWerf can read: {error}.")))?;
    if catalog.catalog_version != CATALOG_VERSION {
        return Err(invalid(format!(
            "It is catalog format {}; this InfraWerf reads format {CATALOG_VERSION}.",
            catalog.catalog_version
        )));
    }
    if !plain(&catalog.name, 100) {
        return Err(invalid("Its name is missing or too long."));
    }
    if catalog.plugins.len() > MAX_CATALOG_ENTRIES {
        return Err(invalid(format!(
            "It lists more than {MAX_CATALOG_ENTRIES} plugins."
        )));
    }
    let mut seen = BTreeSet::new();
    for entry in &catalog.plugins {
        let label = &entry.id;
        let ok_id = plain(&entry.id, 100)
            && entry
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
        if !ok_id || !seen.insert(entry.id.clone()) {
            return Err(invalid(format!(
                "The plugin ID \"{label}\" is not valid or is listed twice."
            )));
        }
        let fields_ok = plain(&entry.name, 100)
            && plain(&entry.version, 40)
            && entry.description.chars().count() <= 1000
            && entry.author.chars().count() <= 100
            && entry.license.chars().count() <= 100
            && entry.capabilities.len() <= 32
            && entry.commands.len() <= 64
            && entry.commands.iter().all(|command| {
                plain(&command.id, 100)
                    && !command.argv.is_empty()
                    && command.argv.len() <= 16
                    && command.argv.iter().all(|arg| arg.chars().count() <= 200)
            });
        if !fields_ok {
            return Err(invalid(format!(
                "The entry for {label} has a field that is missing or too long."
            )));
        }
        if https_address(&entry.archive).is_err() || !archive_name(&entry.archive) {
            return Err(invalid(format!(
                "The archive of {label} is not an https:// address of a .zip or .tar.gz file."
            )));
        }
        if !sha(&entry.archive_sha256) || !sha(&entry.manifest_sha256) {
            return Err(invalid(format!(
                "A SHA-256 of {label} is not 64 lower-case hexadecimal digits."
            )));
        }
        if entry.key_id != key_id {
            return Err(invalid(format!(
                "{label} is signed by key {}, not by this catalog's key {key_id}.",
                entry.key_id
            )));
        }
    }
    Ok(catalog)
}

/// The first-party catalog's address and key, if one is built in.
pub fn first_party() -> Option<(String, String)> {
    if let Some(value) = std::env::var_os(FIRST_PARTY_TEST_ENV) {
        let value = value.to_string_lossy().into_owned();
        let (url, key_path) = value.split_once('|')?;
        let key = std::fs::read_to_string(key_path).ok()?;
        return Some((url.to_owned(), key));
    }
    FIRST_PARTY_KEY.map(|key| (FIRST_PARTY_URL.to_owned(), key.to_owned()))
}

/// Fetches a catalog and its signature and checks both. Nothing is saved.
pub fn fetch_catalog(url: &str, key: &str) -> Result<Catalog, InstallProblem> {
    https_address(url)?;
    let (_, key_id) = public_key(key)?;
    let agent = agent()?;
    let bytes = fetch(&agent, url, MAX_CATALOG_BYTES)?.ok_or_else(|| {
        InstallProblem::new(
            Code::Unreadable,
            format!("{url} could not be fetched: the server has nothing there."),
        )
    })?;
    let signature = fetch(
        &agent,
        &format!("{url}{}", crate::plugin_install::SIGNATURE_SUFFIX),
        crate::plugin_install::MAX_SIGNATURE_BYTES,
    )?;
    verify_signature(&bytes, signature.as_deref(), key).map_err(|problem| match problem.code {
        Code::SignatureMissing => InstallProblem::new(
            problem.code,
            "There is no index.json.minisig signature next to the catalog.",
        ),
        Code::SignatureInvalid => InstallProblem::new(
            problem.code,
            "The catalog's signature does not match its key. It may have been changed, or signed with another key.",
        ),
        _ => problem,
    })?;
    parse(&bytes, &key_id)
}

/// What a manifest runs, as a catalog lists it.
pub fn listing(manifest: &PluginManifest) -> (Vec<Capability>, Vec<CatalogCommand>) {
    let commands = manifest
        .contributions
        .iter()
        .filter_map(|c| {
            c.command.as_ref().map(|command| CatalogCommand {
                id: c.id.clone(),
                argv: command.argv.clone(),
            })
        })
        .collect();
    (manifest.capabilities.clone(), commands)
}

/// A downloaded plugin must be exactly what its catalog entry listed.
pub fn check_entry(prepared: &Prepared, entry: &CatalogEntry) -> Result<(), InstallProblem> {
    if prepared.archive_sha256.as_deref() != Some(entry.archive_sha256.as_str()) {
        return Err(mismatch("The archive is not the one the catalog lists."));
    }
    if prepared.signer_key_id.as_deref() != Some(entry.key_id.as_str()) {
        return Err(mismatch(format!(
            "The archive is not signed by the catalog's key {}.",
            entry.key_id
        )));
    }
    let manifest = prepared
        .files
        .iter()
        .find(|(path, _)| path == MANIFEST_FILE)
        .map(|(_, bytes)| sha256_hex(bytes))
        .unwrap_or_default();
    if manifest != entry.manifest_sha256 {
        return Err(mismatch(format!(
            "Its {MANIFEST_FILE} is not the one the catalog lists."
        )));
    }
    let m = &prepared.manifest;
    if m.id != entry.id || m.version != entry.version || m.api_version != entry.api_version {
        return Err(mismatch(format!(
            "It is {} {}, but the catalog lists {} {}.",
            m.id, m.version, entry.id, entry.version
        )));
    }
    if listing(m) != (entry.capabilities.clone(), entry.commands.clone()) {
        return Err(mismatch(
            "What it asks for or runs is not what the catalog listed.",
        ));
    }
    Ok(())
}

/// One plugin as the Store shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StoreEntryView {
    pub entry: CatalogEntry,
    /// This InfraWerf supports the plugin API version it needs.
    pub supported: bool,
    /// The version installed now, if any.
    pub installed_version: Option<String>,
    /// The catalog lists a newer version than the one installed.
    pub newer: bool,
    /// The installed version was signed by this catalog's key, so an update
    /// from here may be checked (T086).
    pub same_signer: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct CatalogSourceView {
    pub id: String,
    pub url: String,
    pub key_id: String,
    /// The first-party catalog, built in.
    pub builtin: bool,
    pub added_at: String,
    /// When it was last fetched and checked.
    pub fetched_at: Option<String>,
    /// Why the last fetch was refused, if it was.
    pub problem: Option<InstallProblem>,
    /// The catalog's own name, once fetched.
    pub name: Option<String>,
    pub plugins: Vec<StoreEntryView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StoreState {
    pub contract_version: u32,
    pub sources: Vec<CatalogSourceView>,
    /// Hours between scheduled update checks; `None` is off, the default.
    pub check_every_hours: Option<u32>,
    pub last_check_at: Option<String>,
}

/// The answer to adding a catalog: the store, or why it was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SourceAdded {
    pub contract_version: u32,
    pub state: Option<StoreState>,
    pub problem: Option<InstallProblem>,
}

/// A catalog's address and key, read from the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: String,
    pub url: String,
    pub key: String,
    pub builtin: bool,
}

fn log(
    db: &rusqlite::Connection,
    action: &str,
    outcome: ActivityOutcome,
    detail: &str,
) -> Result<(), AtlasError> {
    record(db, ("", STORE_LOG_NAME), None, action, outcome, detail)
}

impl Store {
    /// Keeps the built-in catalog's row in line with this build.
    fn store_sync_builtin(&mut self) -> Result<(), AtlasError> {
        match first_party() {
            Some((url, key)) => {
                let key_id = public_key(&key)
                    .map(|(_, id)| id)
                    .map_err(|_| AtlasError::new(ErrorCode::InvalidInput))?;
                let current: Option<(String, String)> = self
                    .db
                    .query_row(
                        "SELECT url,key_id FROM plugin_source WHERE id=?",
                        [FIRST_PARTY_SOURCE],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()
                    .map_err(sql_error)?;
                if current != Some((url.clone(), key_id.clone())) {
                    // A different address or key: what was fetched before
                    // no longer counts.
                    let transaction = self.db.transaction().map_err(sql_error)?;
                    // A catalog the owner added at this address gives way to
                    // the built-in one. Plugins installed from it count as
                    // built in only if the same key signed them.
                    let added: Option<(String, String)> = transaction
                        .query_row(
                            "SELECT id,key_id FROM plugin_source WHERE url=? AND id<>?",
                            params![url, FIRST_PARTY_SOURCE],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        )
                        .optional()
                        .map_err(sql_error)?;
                    transaction
                        .execute(
                            "DELETE FROM plugin_source WHERE id=? OR url=?",
                            params![FIRST_PARTY_SOURCE, url],
                        )
                        .map_err(sql_error)?;
                    transaction
                        .execute(
                            "INSERT INTO plugin_source(id,url,public_key,key_id,builtin,added_at) VALUES(?,?,?,?,1,?)",
                            params![FIRST_PARTY_SOURCE, url, key, key_id, Utc::now().to_rfc3339()],
                        )
                        .map_err(sql_error)?;
                    if let Some((added_id, added_key)) = added {
                        if added_key == key_id {
                            transaction
                                .execute(
                                    "UPDATE plugin_origin SET source_id=?,builtin=1 WHERE source_id=?",
                                    params![FIRST_PARTY_SOURCE, added_id],
                                )
                                .map_err(sql_error)?;
                        }
                        log(
                            &transaction,
                            ACTION_REMOVE_SOURCE,
                            ActivityOutcome::Done,
                            &format!("{url}: replaced by the built-in catalog at the same address"),
                        )?;
                    }
                    transaction.commit().map_err(sql_error)?;
                }
            }
            None => {
                self.db
                    .execute("DELETE FROM plugin_source WHERE builtin=1", [])
                    .map_err(sql_error)?;
            }
        }
        Ok(())
    }

    /// Every catalog with what it last listed, compared with what is installed.
    pub fn store_state(&mut self, directory: &Path) -> Result<StoreState, AtlasError> {
        self.store_sync_builtin()?;
        let (installed, _) = crate::plugin_host::discover(directory);
        let mut statement = self
            .db
            .prepare("SELECT id,url,key_id,builtin,added_at,fetched_at,catalog,problem FROM plugin_source ORDER BY builtin DESC, added_at, id")
            .map_err(sql_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, bool>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                ))
            })
            .map_err(sql_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql_error)?;
        drop(statement);
        let mut sources = Vec::new();
        for (id, url, key_id, builtin, added_at, fetched_at, catalog, problem) in rows {
            let catalog: Option<Catalog> =
                catalog.and_then(|text| serde_json::from_str(&text).ok());
            let mut plugins = Vec::new();
            for entry in catalog
                .as_ref()
                .map(|c| c.plugins.clone())
                .unwrap_or_default()
            {
                let current = installed.iter().find(|p| p.manifest.id == entry.id);
                let signer = self.store_signer(&entry.id)?;
                plugins.push(StoreEntryView {
                    supported: entry.api_version <= PLUGIN_API_VERSION,
                    installed_version: current.map(|p| p.manifest.version.clone()),
                    newer: current.is_some_and(|p| {
                        crate::plugin_install::compare_versions(&entry.version, &p.manifest.version)
                            == std::cmp::Ordering::Greater
                    }),
                    same_signer: current.is_some() && signer.as_deref() == Some(key_id.as_str()),
                    entry,
                });
            }
            sources.push(CatalogSourceView {
                id,
                url,
                key_id,
                builtin,
                added_at,
                fetched_at,
                problem: problem.and_then(|text| serde_json::from_str(&text).ok()),
                name: catalog.map(|c| c.name),
                plugins,
            });
        }
        let (check_every_hours, last_check_at) = self.store_schedule()?;
        Ok(StoreState {
            contract_version: CONTRACT_VERSION,
            sources,
            check_every_hours,
            last_check_at,
        })
    }

    /// The key ID the installed version was verified with, if any.
    pub fn store_signer(&self, plugin: &str) -> Result<Option<String>, AtlasError> {
        Ok(self
            .db
            .query_row(
                "SELECT signer_key_id FROM plugin_install WHERE plugin_id=?",
                [plugin],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()
            .map_err(sql_error)?
            .flatten())
    }

    /// Adds a catalog. Nothing is fetched until the owner presses Refresh.
    pub fn store_add_source(
        &mut self,
        url: &str,
        key: &str,
    ) -> Result<Result<String, InstallProblem>, AtlasError> {
        let url = url.trim();
        if let Err(problem) = https_address(url) {
            return Ok(Err(problem));
        }
        let key_id = match public_key(key) {
            Ok((_, id)) => id,
            Err(problem) => return Ok(Err(problem)),
        };
        let count: u32 = self
            .db
            .query_row(
                "SELECT COUNT(*) FROM plugin_source WHERE builtin=0",
                [],
                |row| row.get(0),
            )
            .map_err(sql_error)?;
        if count as usize >= MAX_SOURCES {
            return Ok(Err(invalid(format!(
                "At most {MAX_SOURCES} catalogs can be added."
            ))));
        }
        let taken: bool = self
            .db
            .query_row(
                "SELECT COUNT(*) FROM plugin_source WHERE url=?",
                [url],
                |row| row.get::<_, u32>(0),
            )
            .map_err(sql_error)?
            > 0;
        if taken {
            return Ok(Err(invalid("This catalog is already added.")));
        }
        let id = format!(
            "catalog-{}",
            &uuid::Uuid::new_v4().simple().to_string()[..12]
        );
        let key = key.trim();
        self.db
            .execute(
                "INSERT INTO plugin_source(id,url,public_key,key_id,builtin,added_at) VALUES(?,?,?,?,0,?)",
                params![id, url, key, key_id, Utc::now().to_rfc3339()],
            )
            .map_err(sql_error)?;
        log(
            &self.db,
            ACTION_ADD_SOURCE,
            ActivityOutcome::Done,
            &format!("{url} (key {key_id})"),
        )?;
        Ok(Ok(id))
    }

    /// Removes a catalog the owner added. Plugins installed from it stay.
    pub fn store_remove_source(&mut self, id: &str) -> Result<(), AtlasError> {
        let url: Option<String> = self
            .db
            .query_row(
                "SELECT url FROM plugin_source WHERE id=? AND builtin=0",
                [id],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql_error)?;
        let url = url.ok_or_else(|| AtlasError::new(ErrorCode::NotFound))?;
        self.db
            .execute("DELETE FROM plugin_source WHERE id=?", [id])
            .map_err(sql_error)?;
        log(&self.db, ACTION_REMOVE_SOURCE, ActivityOutcome::Done, &url)
    }

    pub fn store_sources(&mut self) -> Result<Vec<Source>, AtlasError> {
        self.store_sync_builtin()?;
        let mut statement = self
            .db
            .prepare("SELECT id,url,public_key,builtin FROM plugin_source ORDER BY builtin DESC, added_at, id")
            .map_err(sql_error)?;
        statement
            .query_map([], |row| {
                Ok(Source {
                    id: row.get(0)?,
                    url: row.get(1)?,
                    key: row.get(2)?,
                    builtin: row.get(3)?,
                })
            })
            .map_err(sql_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql_error)
    }

    /// Saves what a fetch found and logs the fetch. A refused fetch keeps
    /// what the catalog listed before, with the reason beside it.
    pub fn store_save_fetch(
        &mut self,
        source: &Source,
        fetched: &Result<Catalog, InstallProblem>,
        scheduled: bool,
    ) -> Result<(), AtlasError> {
        let now = Utc::now().to_rfc3339();
        let when = if scheduled { "Scheduled check: " } else { "" };
        match fetched {
            Ok(catalog) => {
                let text = serde_json::to_string(catalog)
                    .map_err(|_| AtlasError::new(ErrorCode::IoFailure))?;
                self.db
                    .execute(
                        "UPDATE plugin_source SET fetched_at=?,catalog=?,problem=NULL WHERE id=? AND url=?",
                        params![now, text, source.id, source.url],
                    )
                    .map_err(sql_error)?;
                log(
                    &self.db,
                    ACTION_FETCH,
                    ActivityOutcome::Done,
                    &format!("{when}{}: {} plugins", source.url, catalog.plugins.len()),
                )
            }
            Err(problem) => {
                let text = serde_json::to_string(problem)
                    .map_err(|_| AtlasError::new(ErrorCode::IoFailure))?;
                self.db
                    .execute(
                        "UPDATE plugin_source SET problem=? WHERE id=? AND url=?",
                        params![text, source.id, source.url],
                    )
                    .map_err(sql_error)?;
                log(
                    &self.db,
                    ACTION_FETCH,
                    ActivityOutcome::Refused,
                    &format!("{when}{}: {}", source.url, name(problem.code)),
                )
            }
        }
    }

    /// A plugin's entry in a catalog as last fetched, with the catalog.
    pub fn store_entry(
        &mut self,
        source_id: &str,
        plugin: &str,
    ) -> Result<Option<(Source, CatalogEntry)>, AtlasError> {
        let Some(source) = self
            .store_sources()?
            .into_iter()
            .find(|s| s.id == source_id)
        else {
            return Ok(None);
        };
        let catalog: Option<String> = self
            .db
            .query_row(
                "SELECT catalog FROM plugin_source WHERE id=?",
                [source_id],
                |row| row.get(0),
            )
            .map_err(sql_error)?;
        let entry = catalog
            .and_then(|text| serde_json::from_str::<Catalog>(&text).ok())
            .and_then(|c| c.plugins.into_iter().find(|e| e.id == plugin));
        Ok(entry.map(|entry| (source, entry)))
    }

    /// Remembers which catalog a plugin was installed from.
    pub fn store_record_origin(&mut self, plugin: &str, source: &Source) -> Result<(), AtlasError> {
        self.db
            .execute(
                "INSERT INTO plugin_origin(plugin_id,source_id,builtin,reviewed) VALUES(?,?,?,0)
                 ON CONFLICT(plugin_id) DO UPDATE SET source_id=excluded.source_id,builtin=excluded.builtin,reviewed=0",
                params![plugin, source.id, source.builtin],
            )
            .map_err(sql_error)?;
        Ok(())
    }

    /// The scheduled update check (T086): hours between checks, and when
    /// the last one ran.
    pub fn store_schedule(&self) -> Result<(Option<u32>, Option<String>), AtlasError> {
        Ok(self
            .db
            .query_row(
                "SELECT check_every_hours,last_check_at FROM store_settings WHERE id=1",
                [],
                |row| {
                    Ok((
                        row.get::<_, Option<u32>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                    ))
                },
            )
            .optional()
            .map_err(sql_error)?
            .unwrap_or((None, None)))
    }

    /// Sets the update-check schedule; `None` turns it off.
    pub fn store_set_schedule(&mut self, hours: Option<u32>) -> Result<(), AtlasError> {
        if hours.is_some_and(|h| !CHECK_INTERVALS.contains(&h)) {
            return Err(AtlasError::new(ErrorCode::InvalidInput));
        }
        self.db
            .execute(
                "INSERT INTO store_settings(id,check_every_hours) VALUES(1,?)
                 ON CONFLICT(id) DO UPDATE SET check_every_hours=excluded.check_every_hours",
                [hours],
            )
            .map_err(sql_error)?;
        let detail = hours.map_or("off".to_owned(), |h| format!("every {h} hours"));
        log(
            &self.db,
            ACTION_CHECK_SCHEDULE,
            ActivityOutcome::Done,
            &detail,
        )
    }

    /// Whether a scheduled check is due now; marks it started if so.
    pub fn store_check_due(&mut self) -> Result<bool, AtlasError> {
        let (hours, last) = self.store_schedule()?;
        let Some(hours) = hours else { return Ok(false) };
        let due = last
            .and_then(|at| chrono::DateTime::parse_from_rfc3339(&at).ok())
            .is_none_or(|at| {
                Utc::now() - at.with_timezone(&Utc) >= chrono::Duration::hours(hours.into())
            });
        if due {
            self.db
                .execute(
                    "UPDATE store_settings SET last_check_at=? WHERE id=1",
                    [Utc::now().to_rfc3339()],
                )
                .map_err(sql_error)?;
        }
        Ok(due)
    }

    /// Records that an update check of every catalog ran now.
    pub fn store_checked(&mut self) -> Result<(), AtlasError> {
        self.db
            .execute(
                "INSERT INTO store_settings(id,last_check_at) VALUES(1,?)
                 ON CONFLICT(id) DO UPDATE SET last_check_at=excluded.last_check_at",
                [Utc::now().to_rfc3339()],
            )
            .map_err(sql_error)?;
        Ok(())
    }

    /// A plugin from a catalog other than the built-in one may be enabled
    /// only Read-only the first time (D077-4). `Ok(false)` refuses.
    pub fn store_allows_trust(
        &self,
        plugin: &str,
        trust: crate::plugin_host::TrustLevel,
    ) -> Result<bool, AtlasError> {
        let origin: Option<(bool, bool)> = self
            .db
            .query_row(
                "SELECT builtin,reviewed FROM plugin_origin WHERE plugin_id=?",
                [plugin],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(sql_error)?;
        Ok(match origin {
            Some((false, false)) => trust == crate::plugin_host::TrustLevel::ReadOnly,
            _ => true,
        })
    }

    /// Whether a plugin came from a catalog, and which.
    pub fn store_origin(&self, plugin: &str) -> Result<Option<(String, bool)>, AtlasError> {
        self.db
            .query_row(
                "SELECT source_id,builtin FROM plugin_origin WHERE plugin_id=?",
                [plugin],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(sql_error)
    }
}

/// Marks a store plugin as reviewed by its first enable, inside that
/// enable's transaction.
pub(crate) fn store_mark_reviewed(
    db: &rusqlite::Connection,
    plugin: &str,
) -> Result<(), AtlasError> {
    db.execute(
        "UPDATE plugin_origin SET reviewed=1 WHERE plugin_id=?",
        [plugin],
    )
    .map_err(sql_error)?;
    Ok(())
}

pub fn typescript_contracts(config: &Config) -> String {
    [
        CatalogCommand::decl(config),
        CatalogEntry::decl(config),
        StoreEntryView::decl(config),
        CatalogSourceView::decl(config),
        StoreState::decl(config),
        SourceAdded::decl(config),
    ]
    .into_iter()
    .map(|d| format!("export {d}\n"))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> CatalogEntry {
        CatalogEntry {
            id: "lab.homelab.updates".into(),
            name: "Updates".into(),
            description: "".into(),
            version: "1.1.0".into(),
            api_version: 3,
            author: "".into(),
            license: "MIT".into(),
            capabilities: vec![Capability::ReadSavedState],
            commands: vec![CatalogCommand {
                id: "pending".into(),
                argv: vec!["checkupdates".into()],
            }],
            archive: "https://example.org/updates.zip".into(),
            archive_sha256: "a".repeat(64),
            manifest_sha256: "b".repeat(64),
            key_id: "0123456789ABCDEF".into(),
        }
    }
    fn catalog(entries: Vec<CatalogEntry>) -> Vec<u8> {
        serde_json::to_vec(&Catalog {
            catalog_version: 1,
            name: "Test".into(),
            plugins: entries,
        })
        .unwrap()
    }
    fn code(result: Result<Catalog, InstallProblem>) -> Code {
        result.unwrap_err().code
    }

    #[test]
    fn a_valid_catalog_reads_and_each_bad_entry_is_refused() {
        let key = "0123456789ABCDEF";
        assert_eq!(
            parse(&catalog(vec![entry()]), key).unwrap().plugins.len(),
            1
        );
        let mut other_key = entry();
        other_key.key_id = "FEDCBA9876543210".into();
        let mut http = entry();
        http.archive = "http://example.org/updates.zip".into();
        let mut not_archive = entry();
        not_archive.archive = "https://example.org/updates.exe".into();
        let mut short_sha = entry();
        short_sha.archive_sha256 = "abc".into();
        let mut upper_sha = entry();
        upper_sha.manifest_sha256 = "B".repeat(64);
        let mut bad_id = entry();
        bad_id.id = "lab/../evil".into();
        let mut no_argv = entry();
        no_argv.commands[0].argv.clear();
        for bad in [
            other_key,
            http,
            not_archive,
            short_sha,
            upper_sha,
            bad_id,
            no_argv,
        ] {
            assert_eq!(code(parse(&catalog(vec![bad]), key)), Code::CatalogInvalid);
        }
        assert_eq!(
            code(parse(&catalog(vec![entry(), entry()]), key)),
            Code::CatalogInvalid
        );
        assert_eq!(code(parse(b"not json", key)), Code::CatalogInvalid);
        let mut newer: serde_json::Value = serde_json::from_slice(&catalog(vec![])).unwrap();
        newer["catalog_version"] = 2.into();
        assert_eq!(
            code(parse(&serde_json::to_vec(&newer).unwrap(), key)),
            Code::CatalogInvalid
        );
        let mut extra: serde_json::Value = serde_json::from_slice(&catalog(vec![entry()])).unwrap();
        extra["plugins"][0]["install_script"] = "rm -rf /".into();
        assert_eq!(
            code(parse(&serde_json::to_vec(&extra).unwrap(), key)),
            Code::CatalogInvalid
        );
    }
}
