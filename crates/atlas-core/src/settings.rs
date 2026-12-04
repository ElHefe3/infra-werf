//! The layered settings store (T073, D070).
//!
//! A setting resolves person, then workspace, then the built-in default. A
//! workspace may lock a setting its definition allows it to lock; a locked
//! setting ignores the person layer. Every reading names the layer it came
//! from so the interface can show where a value comes from (P6).
//!
//! Both layers live in the workspace database, so they are included in its
//! backups and come back on restore. On a single-owner install the owner is
//! the only person and nothing here asks for anything extra (P2).
use crate::store::sql_error;
use crate::{AtlasError, ErrorCode, Store};
use chrono::Utc;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::{Config, TS};

/// Added without a schema version change, like the plugin tables.
pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS setting_workspace (
 key TEXT PRIMARY KEY, value TEXT NOT NULL, locked INTEGER NOT NULL DEFAULT 0,
 actor TEXT NOT NULL, changed_at TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS setting_person (
 person TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, changed_at TEXT NOT NULL,
 PRIMARY KEY(person, key));
";

/// The person on a single-owner install.
pub const OWNER: &str = "owner";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingKind {
    Bool,
    Int,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(untagged)]
pub enum SettingValue {
    Bool(bool),
    Int(i32),
    Text(String),
}

impl SettingValue {
    fn kind(&self) -> SettingKind {
        match self {
            Self::Bool(_) => SettingKind::Bool,
            Self::Int(_) => SettingKind::Int,
            Self::Text(_) => SettingKind::Text,
        }
    }
}

/// What a setting is: its type, default, and whether a workspace may lock it.
#[derive(Debug, Clone, Copy)]
pub struct SettingDef {
    pub key: &'static str,
    pub kind: SettingKind,
    pub default: fn() -> SettingValue,
    pub lockable: bool,
}

/// The settings built in today. Existing preferences are not moved here
/// without the owner asking (T073 exclusions).
pub const BUILT_IN: &[SettingDef] = &[
    SettingDef {
        key: "map.show_labels",
        kind: SettingKind::Bool,
        default: || SettingValue::Bool(true),
        lockable: false,
    },
    SettingDef {
        key: "activity.page_size",
        kind: SettingKind::Int,
        default: || SettingValue::Int(100),
        lockable: true,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SettingLayer {
    Default,
    Workspace,
    Person,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SettingReading {
    pub key: String,
    pub value: SettingValue,
    /// Where the value came from.
    pub layer: SettingLayer,
    /// The workspace locked this setting, so a personal value is ignored.
    pub locked: bool,
    /// The workspace layer's own value, shown even when a personal value
    /// answers instead.
    pub workspace: Option<SettingValue>,
    /// Whether a workspace may lock this setting.
    pub lockable: bool,
}

fn def<'a>(defs: &'a [SettingDef], key: &str) -> Result<&'a SettingDef, AtlasError> {
    defs.iter()
        .find(|d| d.key == key)
        .ok_or_else(|| AtlasError::new(ErrorCode::NotFound))
}

fn encode(value: &SettingValue) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

fn decode(def: &SettingDef, text: &str) -> Option<SettingValue> {
    let value: SettingValue = serde_json::from_str(text).ok()?;
    (value.kind() == def.kind).then_some(value)
}

fn write_workspace(
    db: &rusqlite::Connection,
    actor: &str,
    key: &str,
    value: &SettingValue,
    locked: bool,
) -> Result<(), AtlasError> {
    db.execute(
        "INSERT INTO setting_workspace(key,value,locked,actor,changed_at) VALUES(?,?,?,?,?)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value,locked=excluded.locked,
           actor=excluded.actor,changed_at=excluded.changed_at",
        params![
            key,
            encode(value),
            locked as i64,
            actor,
            Utc::now().to_rfc3339()
        ],
    )
    .map_err(sql_error)?;
    Ok(())
}

fn check(def: &SettingDef, value: &SettingValue) -> Result<(), AtlasError> {
    if value.kind() == def.kind {
        Ok(())
    } else {
        Err(AtlasError::new(ErrorCode::InvalidInput))
    }
}

impl Store {
    pub fn setting(&self, key: &str) -> Result<SettingReading, AtlasError> {
        self.setting_for(BUILT_IN, OWNER, key)
    }

    pub fn setting_for(
        &self,
        defs: &[SettingDef],
        person: &str,
        key: &str,
    ) -> Result<SettingReading, AtlasError> {
        let def = def(defs, key)?;
        let workspace: Option<(String, bool)> = self
            .db
            .query_row(
                "SELECT value,locked FROM setting_workspace WHERE key=?",
                [key],
                |row| Ok((row.get(0)?, row.get::<_, i64>(1)? != 0)),
            )
            .optional()
            .map_err(sql_error)?;
        let locked = def.lockable && workspace.as_ref().is_some_and(|(_, locked)| *locked);
        let shared = workspace.as_ref().and_then(|(text, _)| decode(def, text));
        let lockable = def.lockable;
        if !locked {
            let own: Option<String> = self
                .db
                .query_row(
                    "SELECT value FROM setting_person WHERE person=? AND key=?",
                    params![person, key],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql_error)?;
            // A stored value that no longer fits its definition is ignored,
            // never trusted: the next layer answers instead.
            if let Some(value) = own.and_then(|text| decode(def, &text)) {
                return Ok(SettingReading {
                    key: key.into(),
                    value,
                    layer: SettingLayer::Person,
                    locked,
                    workspace: shared,
                    lockable,
                });
            }
        }
        if let Some(value) = shared.clone() {
            return Ok(SettingReading {
                key: key.into(),
                value,
                layer: SettingLayer::Workspace,
                locked,
                workspace: shared,
                lockable,
            });
        }
        Ok(SettingReading {
            key: key.into(),
            value: (def.default)(),
            layer: SettingLayer::Default,
            locked: false,
            workspace: None,
            lockable,
        })
    }

    /// Every built-in setting with its source.
    pub fn settings(&self) -> Result<Vec<SettingReading>, AtlasError> {
        BUILT_IN
            .iter()
            .map(|d| self.setting_for(BUILT_IN, OWNER, d.key))
            .collect()
    }

    /// Sets a person's own value. Refused while the workspace has locked it.
    pub fn set_person_setting(
        &mut self,
        defs: &[SettingDef],
        person: &str,
        key: &str,
        value: &SettingValue,
    ) -> Result<(), AtlasError> {
        let definition = def(defs, key)?;
        check(definition, value)?;
        if self.setting_for(defs, person, key)?.locked {
            return Err(AtlasError::new(ErrorCode::Denied));
        }
        self.db
            .execute(
                "INSERT INTO setting_person(person,key,value,changed_at) VALUES(?,?,?,?)
                 ON CONFLICT(person,key) DO UPDATE SET value=excluded.value,changed_at=excluded.changed_at",
                params![person, key, encode(value), Utc::now().to_rfc3339()],
            )
            .map_err(sql_error)?;
        Ok(())
    }

    /// Removes a person's own value so the next layer answers.
    pub fn clear_person_setting(
        &mut self,
        defs: &[SettingDef],
        person: &str,
        key: &str,
    ) -> Result<(), AtlasError> {
        def(defs, key)?;
        self.db
            .execute(
                "DELETE FROM setting_person WHERE person=? AND key=?",
                params![person, key],
            )
            .map_err(sql_error)?;
        Ok(())
    }

    /// Sets the workspace value, naming who changed it, and queues the change
    /// for sharing (T074). Locking is refused for a setting whose definition
    /// does not allow it.
    pub fn set_workspace_setting(
        &mut self,
        defs: &[SettingDef],
        actor: &str,
        key: &str,
        value: &SettingValue,
        locked: bool,
    ) -> Result<(), AtlasError> {
        let definition = def(defs, key)?;
        check(definition, value)?;
        if locked && !definition.lockable {
            return Err(AtlasError::new(ErrorCode::Denied));
        }
        if actor.trim().is_empty() {
            return Err(AtlasError::new(ErrorCode::InvalidInput));
        }
        let tx = self.db.transaction().map_err(sql_error)?;
        write_workspace(&tx, actor, key, value, locked)?;
        Store::enqueue_change(&tx, key, Some(value), locked, actor)?;
        tx.commit().map_err(sql_error)
    }

    /// Stores a workspace value without queuing it: used when the server's
    /// own value replaces the local one.
    pub(crate) fn store_workspace_setting(
        &mut self,
        defs: &[SettingDef],
        actor: &str,
        key: &str,
        value: &SettingValue,
        locked: bool,
    ) -> Result<(), AtlasError> {
        check(def(defs, key)?, value)?;
        write_workspace(&self.db, actor, key, value, locked)
    }

    pub fn clear_workspace_setting(
        &mut self,
        defs: &[SettingDef],
        key: &str,
    ) -> Result<(), AtlasError> {
        def(defs, key)?;
        let tx = self.db.transaction().map_err(sql_error)?;
        let removed = tx
            .execute("DELETE FROM setting_workspace WHERE key=?", [key])
            .map_err(sql_error)?;
        if removed > 0 {
            Store::enqueue_change(&tx, key, None, false, "owner")?;
        }
        tx.commit().map_err(sql_error)
    }

    /// Who last changed a workspace setting, if it has a value.
    pub fn workspace_setting_actor(&self, key: &str) -> Result<Option<String>, AtlasError> {
        self.db
            .query_row(
                "SELECT actor FROM setting_workspace WHERE key=?",
                [key],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql_error)
    }
}

pub fn typescript_contracts(config: &Config) -> String {
    [
        SettingValue::decl(config),
        SettingLayer::decl(config),
        SettingReading::decl(config),
    ]
    .into_iter()
    .map(|d| {
        format!(
            "export {d}
"
        )
    })
    .collect()
}
