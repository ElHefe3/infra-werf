//! Policy profiles (T072): *strict*, *balanced* and *open*.
//!
//! A profile is a ready-made [`Policy`]. Strict is today's behaviour and the
//! default. Balanced and open change only numeric limits and the argument
//! character set, never a fixed rule: they do not allow the terminal
//! capability, add forbidden-program exceptions, widen capabilities, allow a
//! wide sudo exception or list page origins, because those are separate
//! choices the owner makes one at a time. Values here are proposals until the
//! owner accepts them (T072).
use crate::policy::Policy;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Strict,
    Balanced,
    Open,
}

impl Profile {
    pub const ALL: [Profile; 3] = [Self::Strict, Self::Balanced, Self::Open];

    pub fn word(self) -> &'static str {
        match self {
            Self::Strict => "strict",
            Self::Balanced => "balanced",
            Self::Open => "open",
        }
    }

    pub fn policy(self) -> Policy {
        let mut p = Policy::strict();
        match self {
            Self::Strict => {}
            Self::Balanced => {
                p.manifest.max_manifest_bytes = 256 * 1024;
                p.manifest.max_contributions = 128;
                p.packs.max_arguments = 32;
                p.packs.max_argument_chars = 400;
                p.packs.extra_argument_characters = "*?".into();
                p.sandbox.fuel = 100_000_000;
                p.sandbox.memory_bytes = 32 * 1024 * 1024;
                p.sandbox.host_calls = 400;
                p.install.max_archive_bytes = 20 * 1024 * 1024;
                p.schedule.min_minutes = 1;
                p.schedule.failure_limit = 5;
                p.commands.max_output_bytes = 256 * 1024;
                p.commands.max_duration_secs = 120;
            }
            Self::Open => {
                p.manifest.max_manifest_bytes = 1024 * 1024;
                p.manifest.max_contributions = 256;
                p.packs.max_arguments = 64;
                p.packs.max_argument_chars = 1000;
                p.packs.extra_argument_characters = "*?[]{}~".into();
                p.sandbox.fuel = 400_000_000;
                p.sandbox.memory_bytes = 64 * 1024 * 1024;
                p.sandbox.host_calls = 1000;
                p.install.max_archive_bytes = 50 * 1024 * 1024;
                p.schedule.min_minutes = 1;
                p.schedule.max_minutes = 7 * 24 * 60;
                p.schedule.failure_limit = 10;
                p.commands.max_output_bytes = 1024 * 1024;
                p.commands.max_duration_secs = 600;
            }
        }
        p
    }
}

/// One setting that differs from the strict default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loosened {
    /// The setting, named as in the policy document, e.g. `schedule.min_minutes`.
    pub setting: String,
    pub default: String,
    pub current: String,
}

fn walk(path: &str, strict: &Value, now: &Value, out: &mut Vec<Loosened>) {
    match (strict, now) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, value) in b {
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                walk(&next, a.get(key).unwrap_or(&Value::Null), value, out);
            }
        }
        (a, b) if a != b => out.push(Loosened {
            setting: path.to_owned(),
            default: a.to_string(),
            current: b.to_string(),
        }),
        _ => {}
    }
}

impl Policy {
    /// Every setting that differs from the strict default, so the interface
    /// can mark what has been loosened. `version` is not a setting.
    pub fn loosened(&self) -> Vec<Loosened> {
        let strict = serde_json::to_value(Policy::strict()).expect("a policy serialises");
        let now = serde_json::to_value(self).expect("a policy serialises");
        let mut out = Vec::new();
        walk("", &strict, &now, &mut out);
        out.retain(|l| l.setting != "version");
        out
    }

    /// The profile this policy equals, if it equals one.
    pub fn profile(&self) -> Option<Profile> {
        Profile::ALL.into_iter().find(|p| &p.policy() == self)
    }
}
