//! The owner's chosen safety policy, stored and shown (T072).
//!
//! The effective policy is kept as one document in the workspace database,
//! together with the profile it started from, so it is backed up with the
//! workspace. A missing or unreadable record is the strict policy, never a
//! looser one. Every change writes an activity-log entry naming what changed
//! from what to what.
//!
//! These methods only store and describe. The PIN gate that decides who may
//! call them is in the desktop commands; no plugin-facing path reaches them.
use crate::policy::{self, Policy};
use crate::profiles::Profile;
use crate::store::sql_error;
use crate::{AtlasError, ErrorCode, Store};
use chrono::Utc;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::{Config, TS};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS policy_state (
 id INTEGER PRIMARY KEY CHECK(id=1), profile TEXT NOT NULL, policy_json TEXT NOT NULL,
 changed_at TEXT NOT NULL);
";

pub const ACTION_SET_PROFILE: &str = "set_policy_profile";
pub const ACTION_SET_VALUE: &str = "set_policy_value";

/// One setting on the Safety page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PolicyEntry {
    /// Named as in the policy document, e.g. `schedule.min_minutes`.
    pub setting: String,
    /// Which part of the system it limits, in words.
    pub group: String,
    /// What the rule protects.
    pub protects: String,
    pub default: String,
    pub profile_value: String,
    pub current: String,
    /// Differs from the strict default.
    pub loosened: bool,
    /// Differs from the profile the owner picked.
    pub changed_from_profile: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PolicyState {
    pub contract_version: u32,
    /// The profile the owner picked.
    pub profile: String,
    /// The profile the current values equal exactly, if any.
    pub matches_profile: Option<String>,
    pub entries: Vec<PolicyEntry>,
    pub loosened_count: u32,
    /// The whole policy document, for the raw view.
    pub raw: String,
}

fn groups(setting: &str) -> (&'static str, &'static str) {
    match setting.split('.').next().unwrap_or("") {
        "manifest" => (
            "Plugin manifests",
            "A manifest too large or a plugin asking for the terminal (R03, R04).",
        ),
        "capabilities" => (
            "Capabilities per extension point",
            "A contribution using a power its kind should not have (R05).",
        ),
        "packs" => (
            "Pack commands",
            "A pack changing or leaving the server, or shell tricks in arguments (R06, R07).",
        ),
        "sandbox" => ("Plugin sandbox", "A runaway or greedy plugin module (R09)."),
        "view" => (
            "Plugin pages",
            "Denial of service by a page, and a page calling out (R11, R12).",
        ),
        "install" => ("Installing plugins", "Large or surprise downloads (R13)."),
        "schedule" => ("Schedules", "Hammering a server, runaway loops (R16)."),
        "commands" => ("Command budgets", "Memory and time use by a command (R17)."),
        "elevation" => (
            "Elevation",
            "A plugin gaining root; a sudo exception is never implied (R18).",
        ),
        _ => ("Other", "A safety rule."),
    }
}

fn leaves(path: &str, value: &Value, out: &mut Vec<(String, Value)>) {
    match value {
        Value::Object(map) if !map.is_empty() => {
            for (key, inner) in map {
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                leaves(&next, inner, out);
            }
        }
        _ => out.push((path.to_owned(), value.clone())),
    }
}

fn show(value: &Value) -> String {
    match value {
        Value::String(text) if text.is_empty() => "(none)".into(),
        Value::String(text) => text.clone(),
        Value::Array(items) if items.is_empty() => "(none)".into(),
        Value::Object(map) if map.is_empty() => "(none)".into(),
        other => other.to_string(),
    }
}

fn lookup<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(value, |v, key| v.get(key))
}

/// Sets one leaf in a policy document. The path must already exist, or be
/// inside a map (capability extras), so a typo cannot add a setting.
fn set_path(document: &mut Value, path: &str, value: Value) -> bool {
    let keys: Vec<&str> = path.split('.').collect();
    let Some((last, parents)) = keys.split_last() else {
        return false;
    };
    let mut node = document;
    for key in parents {
        match node.get_mut(*key) {
            Some(next) => node = next,
            None => return false,
        }
    }
    match node {
        Value::Object(map) => {
            map.insert((*last).to_owned(), value);
            true
        }
        _ => false,
    }
}

impl Store {
    /// The stored profile and policy; strict when nothing valid is stored.
    pub fn policy_stored(&self) -> (Profile, Policy) {
        let row: Option<(String, String)> = self
            .db
            .query_row(
                "SELECT profile,policy_json FROM policy_state WHERE id=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .ok()
            .flatten();
        let Some((word, json)) = row else {
            return (Profile::Strict, Policy::strict());
        };
        let profile = Profile::ALL
            .into_iter()
            .find(|p| p.word() == word)
            .unwrap_or(Profile::Strict);
        match Policy::from_json(json.as_bytes()) {
            Ok(policy) => (profile, policy),
            // An unreadable record is the strictest policy, never a looser one.
            Err(_) => (Profile::Strict, Policy::strict()),
        }
    }

    /// Puts the stored policy in force. Called when a workspace opens.
    pub fn policy_activate(&self) {
        let (_, policy) = self.policy_stored();
        if policy::set_active(policy).is_err() {
            let _ = policy::set_active(Policy::strict());
        }
    }

    pub fn policy_state(&self) -> PolicyState {
        let (profile, current) = self.policy_stored();
        let doc = |p: &Policy| serde_json::to_value(p).expect("a policy serialises");
        let (strict, base, now) = (
            doc(&Policy::strict()),
            doc(&profile.policy()),
            doc(&current),
        );
        let mut rows = Vec::new();
        leaves("", &now, &mut rows);
        let mut entries = Vec::new();
        for (setting, value) in rows {
            if setting == "version" {
                continue;
            }
            let (group, protects) = groups(&setting);
            let default = lookup(&strict, &setting).cloned().unwrap_or(Value::Null);
            let from = lookup(&base, &setting).cloned().unwrap_or(Value::Null);
            entries.push(PolicyEntry {
                group: group.into(),
                protects: protects.into(),
                default: show(&default),
                profile_value: show(&from),
                current: show(&value),
                loosened: value != default,
                changed_from_profile: value != from,
                setting,
            });
        }
        // Capability extras are a map: show a row for any that are set.
        let loosened_count = entries.iter().filter(|e| e.loosened).count() as u32;
        PolicyState {
            contract_version: 1,
            profile: profile.word().into(),
            matches_profile: current.profile().map(|p| p.word().into()),
            entries,
            loosened_count,
            raw: serde_json::to_string_pretty(&now).expect("a policy serialises"),
        }
    }

    fn policy_write(&self, profile: Profile, policy: &Policy) -> Result<(), AtlasError> {
        let json =
            serde_json::to_string(policy).map_err(|_| AtlasError::new(ErrorCode::IoFailure))?;
        self.db
            .execute(
                "INSERT INTO policy_state(id,profile,policy_json,changed_at) VALUES(1,?,?,?)
                 ON CONFLICT(id) DO UPDATE SET profile=excluded.profile,policy_json=excluded.policy_json,changed_at=excluded.changed_at",
                params![profile.word(), json, Utc::now().to_rfc3339()],
            )
            .map_err(sql_error)?;
        policy::set_active(policy.clone()).map_err(|_| AtlasError::new(ErrorCode::InvalidInput))
    }

    /// Switches to a profile: every value becomes the profile's. Single-value
    /// changes made before are dropped, and the log says how many settings
    /// differ from strict afterwards.
    pub fn policy_set_profile(&self, profile: Profile) -> Result<(), AtlasError> {
        let (previous, before) = self.policy_stored();
        let after = profile.policy();
        after
            .check()
            .map_err(|_| AtlasError::new(ErrorCode::InvalidInput))?;
        self.policy_write(profile, &after)?;
        crate::plugin_host::record_policy_action(
            &self.db,
            ACTION_SET_PROFILE,
            &format!(
                "{} -> {} ({} settings differ from strict, {} before)",
                previous.word(),
                profile.word(),
                after.loosened().len(),
                before.loosened().len()
            ),
        )
    }

    /// Changes one value. `value` is JSON for that setting.
    pub fn policy_set_value(&self, setting: &str, value: &str) -> Result<(), AtlasError> {
        let (profile, before) = self.policy_stored();
        let new: Value =
            serde_json::from_str(value).map_err(|_| AtlasError::new(ErrorCode::InvalidInput))?;
        if setting == "version" {
            return Err(AtlasError::new(ErrorCode::InvalidInput));
        }
        let mut document = serde_json::to_value(&before).expect("a policy serialises");
        let old = lookup(&document, setting).cloned();
        if !set_path(&mut document, setting, new.clone()) {
            return Err(AtlasError::new(ErrorCode::InvalidInput));
        }
        let after = Policy::from_json(document.to_string().as_bytes())
            .map_err(|_| AtlasError::new(ErrorCode::InvalidInput))?;
        if after == before {
            return Ok(());
        }
        self.policy_write(profile, &after)?;
        crate::plugin_host::record_policy_action(
            &self.db,
            ACTION_SET_VALUE,
            &format!(
                "{setting}: {} -> {}",
                old.as_ref().map_or("(unset)".into(), show),
                show(&new)
            ),
        )
    }
}

pub fn typescript_contracts(config: &Config) -> String {
    [PolicyEntry::decl(config), PolicyState::decl(config)]
        .into_iter()
        .map(|d| {
            format!(
                "export {d}
"
            )
        })
        .collect()
}
