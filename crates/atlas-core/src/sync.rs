//! Shared-setting sync (T074): the local queue, its states and a stand-in
//! server. See `agent/SYNC-CONTRACT.md`.
//!
//! Every change to a workspace setting is queued as it is stored. A server,
//! when one exists, answers each change; the server wins. Nothing here opens
//! a network connection: a [`SyncServer`] is whatever answers, and the stand-in
//! in this file answers for tests.
use crate::settings::{SettingDef, SettingValue};
use crate::store::sql_error;
use crate::{AtlasError, ErrorCode, Store};
use chrono::Utc;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::{Config, TS};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS sync_outbox (
 seq INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT NOT NULL UNIQUE, key TEXT NOT NULL,
 value TEXT, locked INTEGER NOT NULL, actor TEXT NOT NULL, made_at TEXT NOT NULL,
 state TEXT NOT NULL DEFAULT 'queued', detail TEXT NOT NULL DEFAULT '',
 base_revision INTEGER);
CREATE TABLE IF NOT EXISTS sync_state (
 id INTEGER PRIMARY KEY CHECK(id=1), server TEXT, last_ok INTEGER NOT NULL DEFAULT 1);
CREATE TABLE IF NOT EXISTS sync_known (
 key TEXT PRIMARY KEY, revision INTEGER NOT NULL);
";

/// Brings a workspace made before the base revision existed up to date.
/// Run after [`SCHEMA`]; a no-op on a current workspace.
pub fn upgrade(db: &rusqlite::Connection) -> Result<(), AtlasError> {
    let has_base = db
        .prepare("SELECT 1 FROM pragma_table_info('sync_outbox') WHERE name='base_revision'")
        .and_then(|mut s| s.exists([]))
        .map_err(sql_error)?;
    if !has_base {
        db.execute_batch("ALTER TABLE sync_outbox ADD COLUMN base_revision INTEGER;")
            .map_err(sql_error)?;
    }
    Ok(())
}

/// What goes to the server for one change. Nothing else is ever sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub id: String,
    pub key: String,
    /// `None` means the workspace value was removed.
    pub value: Option<SettingValue>,
    pub locked: bool,
    pub actor: String,
    pub made_at: String,
    /// The server revision of this key that the change was made on top of,
    /// as last told to this PC; `None` if the server's value was never seen.
    /// The server answers `conflict` when it holds a different revision.
    pub base_revision: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Accepted {
        revision: u64,
    },
    Rejected {
        reason: String,
    },
    Conflict {
        value: Option<SettingValue>,
        locked: bool,
        revision: u64,
    },
}

/// The server could not be reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreachable;

pub trait SyncServer {
    fn submit(&mut self, change: &Change) -> Result<Reply, Unreachable>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChangeState {
    /// Waiting for a server's answer: "not yet shared".
    Queued,
    Accepted,
    Rejected,
    /// The server held a different value and it replaced the local one.
    Replaced,
    /// The owner has seen a rejected or replaced change.
    Dismissed,
}

impl ChangeState {
    fn word(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Replaced => "replaced",
            Self::Dismissed => "dismissed",
        }
    }
    fn parse(word: &str) -> Self {
        [
            Self::Accepted,
            Self::Rejected,
            Self::Replaced,
            Self::Dismissed,
        ]
        .into_iter()
        .find(|s| s.word() == word)
        .unwrap_or(Self::Queued)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceSync {
    LocalOnly,
    NotYetShared,
    Offline,
    OutOfSync,
    Shared,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ChangeView {
    pub id: String,
    pub key: String,
    pub actor: String,
    pub made_at: String,
    pub state: ChangeState,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SyncStatus {
    pub state: WorkspaceSync,
    pub server: Option<String>,
    /// Changes still waiting for an answer.
    pub queued: u32,
    pub changes: Vec<ChangeView>,
}

pub fn typescript_contracts(config: &Config) -> String {
    [
        ChangeState::decl(config),
        WorkspaceSync::decl(config),
        ChangeView::decl(config),
        SyncStatus::decl(config),
    ]
    .into_iter()
    .map(|d| format!("export {d}\n"))
    .collect()
}

/// How the interface state follows from the counts.
pub fn workspace_state(
    server_attached: bool,
    last_contact_ok: bool,
    queued: u32,
    unresolved: u32,
) -> WorkspaceSync {
    if unresolved > 0 {
        WorkspaceSync::OutOfSync
    } else if server_attached && !last_contact_ok {
        WorkspaceSync::Offline
    } else if queued > 0 {
        WorkspaceSync::NotYetShared
    } else if server_attached {
        WorkspaceSync::Shared
    } else {
        WorkspaceSync::LocalOnly
    }
}

impl Store {
    /// Queues a change inside the caller's transaction.
    pub(crate) fn enqueue_change(
        tx: &rusqlite::Transaction<'_>,
        key: &str,
        value: Option<&SettingValue>,
        locked: bool,
        actor: &str,
    ) -> Result<(), AtlasError> {
        let base: Option<i64> = tx
            .query_row("SELECT revision FROM sync_known WHERE key=?", [key], |r| {
                r.get(0)
            })
            .optional()
            .map_err(sql_error)?;
        tx.execute(
            "INSERT INTO sync_outbox(id,key,value,locked,actor,made_at,base_revision) VALUES(?,?,?,?,?,?,?)",
            params![
                uuid::Uuid::new_v4().simple().to_string(),
                key,
                value.map(|v| serde_json::to_string(v).unwrap_or_default()),
                locked as i64,
                actor,
                Utc::now().to_rfc3339(),
                base
            ],
        )
        .map_err(sql_error)?;
        Ok(())
    }

    /// Records which server this workspace shares with, or none.
    pub fn sync_attach(&mut self, server: Option<&str>) -> Result<(), AtlasError> {
        self.db
            .execute(
                "INSERT INTO sync_state(id,server,last_ok) VALUES(1,?,1)
                 ON CONFLICT(id) DO UPDATE SET server=excluded.server,last_ok=1",
                [server],
            )
            .map_err(sql_error)?;
        Ok(())
    }

    pub fn sync_status(&self) -> Result<SyncStatus, AtlasError> {
        let attached: Option<(Option<String>, bool)> = self
            .db
            .query_row(
                "SELECT server,last_ok FROM sync_state WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get::<_, i64>(1)? != 0)),
            )
            .optional()
            .map_err(sql_error)?;
        let (server, last_ok) = attached.unwrap_or((None, true));
        let mut statement = self
            .db
            .prepare("SELECT id,key,actor,made_at,state,detail FROM sync_outbox WHERE state<>'dismissed' ORDER BY seq")
            .map_err(sql_error)?;
        let changes = statement
            .query_map([], |r| {
                Ok(ChangeView {
                    id: r.get(0)?,
                    key: r.get(1)?,
                    actor: r.get(2)?,
                    made_at: r.get(3)?,
                    state: ChangeState::parse(&r.get::<_, String>(4)?),
                    detail: r.get(5)?,
                })
            })
            .map_err(sql_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql_error)?;
        let queued = changes
            .iter()
            .filter(|c| c.state == ChangeState::Queued)
            .count() as u32;
        let unresolved = changes
            .iter()
            .filter(|c| matches!(c.state, ChangeState::Rejected | ChangeState::Replaced))
            .count() as u32;
        Ok(SyncStatus {
            state: workspace_state(server.is_some(), last_ok, queued, unresolved),
            server,
            queued,
            changes,
        })
    }

    /// Offers every queued change to the server in order. An unreachable
    /// server stops the pass and leaves the rest queued.
    pub fn sync_pass(
        &mut self,
        defs: &[SettingDef],
        server: &mut dyn SyncServer,
    ) -> Result<SyncStatus, AtlasError> {
        loop {
            let next: Option<Change> = self
                .db
                .query_row(
                    "SELECT id,key,value,locked,actor,made_at,base_revision FROM sync_outbox WHERE state='queued' ORDER BY seq LIMIT 1",
                    [],
                    |r| {
                        let text: Option<String> = r.get(2)?;
                        Ok(Change {
                            id: r.get(0)?,
                            key: r.get(1)?,
                            value: text.and_then(|t| serde_json::from_str(&t).ok()),
                            locked: r.get::<_, i64>(3)? != 0,
                            actor: r.get(4)?,
                            made_at: r.get(5)?,
                            base_revision: r.get::<_, Option<i64>>(6)?.map(|v| v as u64),
                        })
                    },
                )
                .optional()
                .map_err(sql_error)?;
            let Some(change) = next else { break };
            match server.submit(&change) {
                Err(Unreachable) => {
                    self.set_contact(false)?;
                    break;
                }
                Ok(reply) => {
                    self.set_contact(true)?;
                    let (state, detail) = match reply {
                        Reply::Accepted { revision } => {
                            self.know_revision(&change.key, revision)?;
                            // This PC's later changes to the key were made on
                            // top of this one, so they now build on its revision.
                            self.db
                                .execute(
                                    "UPDATE sync_outbox SET base_revision=? WHERE key=? AND state='queued' AND id<>?",
                                    params![revision as i64, change.key, change.id],
                                )
                                .map_err(sql_error)?;
                            (ChangeState::Accepted, format!("revision {revision}"))
                        }
                        Reply::Rejected { reason } => (ChangeState::Rejected, reason),
                        Reply::Conflict {
                            value,
                            locked,
                            revision,
                        } => {
                            // Later queued changes to the key keep their old
                            // base: they were made before this PC saw the
                            // server's value, so the server wins over them too.
                            self.know_revision(&change.key, revision)?;
                            self.replace_with_server(defs, &change.key, value.as_ref(), locked)?;
                            (
                                ChangeState::Replaced,
                                format!("the server's value won (revision {revision})"),
                            )
                        }
                    };
                    self.db
                        .execute(
                            "UPDATE sync_outbox SET state=?,detail=? WHERE id=?",
                            params![state.word(), detail, change.id],
                        )
                        .map_err(sql_error)?;
                }
            }
        }
        self.sync_status()
    }

    /// The owner has seen a rejected or replaced change.
    pub fn sync_dismiss(&mut self, id: &str) -> Result<(), AtlasError> {
        let changed = self
            .db
            .execute(
                "UPDATE sync_outbox SET state='dismissed' WHERE id=? AND state IN ('rejected','replaced','accepted')",
                [id],
            )
            .map_err(sql_error)?;
        if changed == 0 {
            return Err(AtlasError::new(ErrorCode::NotFound));
        }
        Ok(())
    }

    /// The server's latest revision of a key, as last told to this PC.
    fn know_revision(&mut self, key: &str, revision: u64) -> Result<(), AtlasError> {
        self.db
            .execute(
                "INSERT INTO sync_known(key,revision) VALUES(?,?)
                 ON CONFLICT(key) DO UPDATE SET revision=excluded.revision",
                params![key, revision as i64],
            )
            .map_err(sql_error)?;
        Ok(())
    }

    fn set_contact(&mut self, ok: bool) -> Result<(), AtlasError> {
        self.db
            .execute("UPDATE sync_state SET last_ok=? WHERE id=1", [ok as i64])
            .map_err(sql_error)?;
        Ok(())
    }

    /// The server's value replaces the local workspace value. Not queued: the
    /// server already has it.
    fn replace_with_server(
        &mut self,
        defs: &[SettingDef],
        key: &str,
        value: Option<&SettingValue>,
        locked: bool,
    ) -> Result<(), AtlasError> {
        match value {
            Some(value) => self.store_workspace_setting(defs, "server", key, value, locked),
            None => {
                self.db
                    .execute("DELETE FROM setting_workspace WHERE key=?", [key])
                    .map_err(sql_error)?;
                Ok(())
            }
        }
    }
}

/// A server in memory for tests and for building the interface: it keeps the
/// newest value per key, can be switched off, and can refuse chosen keys. It
/// decides a conflict the way the contract says a real server does: by the
/// change's base revision.
#[derive(Debug, Default)]
pub struct StandInServer {
    pub online: bool,
    pub refuse_keys: Vec<String>,
    pub values: BTreeMap<String, (Option<SettingValue>, bool, u64)>,
    pub seen: Vec<String>,
    revision: u64,
    /// IDs already applied, with the reply given (a retry gets the same).
    applied: BTreeMap<String, u64>,
}

impl StandInServer {
    pub fn online() -> Self {
        Self {
            online: true,
            ..Self::default()
        }
    }
    /// Another person's change already on the server.
    pub fn hold(&mut self, key: &str, value: SettingValue, locked: bool) {
        self.revision += 1;
        self.values
            .insert(key.into(), (Some(value), locked, self.revision));
    }
}

impl SyncServer for StandInServer {
    fn submit(&mut self, change: &Change) -> Result<Reply, Unreachable> {
        if !self.online {
            return Err(Unreachable);
        }
        if let Some(revision) = self.applied.get(&change.id) {
            return Ok(Reply::Accepted {
                revision: *revision,
            });
        }
        self.seen.push(change.id.clone());
        if self.refuse_keys.contains(&change.key) {
            return Ok(Reply::Rejected {
                reason: "your role may not change this".into(),
            });
        }
        if let Some((value, locked, revision)) = self.values.get(&change.key)
            && change.base_revision != Some(*revision)
        {
            // The change was made on top of an older value (or none): someone
            // else changed the key since. The server wins.
            return Ok(Reply::Conflict {
                value: value.clone(),
                locked: *locked,
                revision: *revision,
            });
        }
        self.revision += 1;
        self.values.insert(
            change.key.clone(),
            (change.value.clone(), change.locked, self.revision),
        );
        self.applied.insert(change.id.clone(), self.revision);
        Ok(Reply::Accepted {
            revision: self.revision,
        })
    }
}
