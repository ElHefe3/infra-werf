//! Safety levels per plugin (T071, D073).
//!
//! A plugin is *sandboxed* (today's behaviour), *trusted* (more room to
//! compute) or *owner* (the most room, and its page may reach the origins the
//! owner listed). A level is an overlay on the active [`Policy`]: it changes
//! only the values in [`LEVEL_TABLE`] and nothing else. No level touches a
//! fixed rule: keys, passwords and raw sessions never reach a plugin at any
//! level, and no level lets a pack run sudo or a shell.
//!
//! This is separate from the older change-confirmation trust
//! (`plugin_host::TrustLevel`), which decides whether each change asks first.
use crate::plugin_sandbox::SandboxLimits;
use crate::policy::Policy;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyLevel {
    Sandboxed,
    Trusted,
    Owner,
}

impl SafetyLevel {
    pub fn word(self) -> &'static str {
        match self {
            Self::Sandboxed => "sandboxed",
            Self::Trusted => "trusted",
            Self::Owner => "owner",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        [Self::Sandboxed, Self::Trusted, Self::Owner]
            .into_iter()
            .find(|level| level.word() == word)
    }
}

/// One value a level changes, as a multiple of the policy's own value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelRow {
    pub level: SafetyLevel,
    /// The policy value, named as in the policy document.
    pub setting: &'static str,
    pub factor: u64,
}

/// Every value a level changes. Anything not listed is the policy's value at
/// every level. Shown to the owner on the plugin's page.
pub const LEVEL_TABLE: &[LevelRow] = &[
    LevelRow {
        level: SafetyLevel::Trusted,
        setting: "sandbox.fuel",
        factor: 4,
    },
    LevelRow {
        level: SafetyLevel::Trusted,
        setting: "sandbox.memory_bytes",
        factor: 4,
    },
    LevelRow {
        level: SafetyLevel::Trusted,
        setting: "sandbox.host_calls",
        factor: 5,
    },
    LevelRow {
        level: SafetyLevel::Owner,
        setting: "sandbox.fuel",
        factor: 10,
    },
    LevelRow {
        level: SafetyLevel::Owner,
        setting: "sandbox.memory_bytes",
        factor: 8,
    },
    LevelRow {
        level: SafetyLevel::Owner,
        setting: "sandbox.host_calls",
        factor: 25,
    },
];

/// What an owner-level plugin's page may do beyond the others, in words for
/// the plugin's page (not a numeric overlay).
pub const OWNER_PAGE_NOTE: &str =
    "Its page may connect to the origins you listed in the policy (none by default).";

/// The rows a level applies, for display.
pub fn rows(level: SafetyLevel) -> Vec<LevelRow> {
    LEVEL_TABLE
        .iter()
        .copied()
        .filter(|r| r.level == level)
        .collect()
}

/// The sandbox limits for a plugin at a level.
pub fn sandbox_limits(policy: &Policy, level: SafetyLevel) -> SandboxLimits {
    let mut limits = policy.sandbox;
    for row in rows(level) {
        match row.setting {
            "sandbox.fuel" => limits.fuel = limits.fuel.saturating_mul(row.factor),
            "sandbox.memory_bytes" => {
                limits.memory_bytes = limits.memory_bytes.saturating_mul(row.factor as usize)
            }
            "sandbox.host_calls" => {
                limits.host_calls = limits.host_calls.saturating_mul(row.factor as u32)
            }
            _ => {}
        }
    }
    limits
}

/// The values a level changes, as plain lines for the plugin's page: what the
/// value is at this level, and what it is without a level. Empty for
/// *sandboxed*, which is the policy itself.
pub fn describe(policy: &Policy, level: SafetyLevel) -> Vec<String> {
    let base = policy.sandbox;
    let at = sandbox_limits(policy, level);
    let mut lines = Vec::new();
    for row in rows(level) {
        let (name, now, was) = match row.setting {
            "sandbox.fuel" => (
                "Computing steps per run",
                at.fuel as u128,
                base.fuel as u128,
            ),
            "sandbox.memory_bytes" => (
                "Memory per run (bytes)",
                at.memory_bytes as u128,
                base.memory_bytes as u128,
            ),
            "sandbox.host_calls" => (
                "Requests to InfraWerf per run",
                at.host_calls as u128,
                base.host_calls as u128,
            ),
            _ => continue,
        };
        lines.push(format!("{name}: {now} instead of {was} (x{})", row.factor));
    }
    if page_may_connect(level) {
        lines.push(OWNER_PAGE_NOTE.to_string());
    }
    lines
}

/// Whether a plugin's page may use the owner-level network origins.
pub fn page_may_connect(level: SafetyLevel) -> bool {
    level == SafetyLevel::Owner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandboxed_is_exactly_the_policy() {
        let p = Policy::strict();
        assert_eq!(sandbox_limits(&p, SafetyLevel::Sandboxed), p.sandbox);
        assert!(!page_may_connect(SafetyLevel::Sandboxed));
        assert!(!page_may_connect(SafetyLevel::Trusted));
    }

    #[test]
    fn a_level_changes_only_the_listed_values() {
        let p = Policy::strict();
        let t = sandbox_limits(&p, SafetyLevel::Trusted);
        assert_eq!(t.fuel, p.sandbox.fuel * 4);
        assert_eq!(t.memory_bytes, p.sandbox.memory_bytes * 4);
        assert_eq!(t.host_calls, p.sandbox.host_calls * 5);
        let mut back = t;
        back.fuel = p.sandbox.fuel;
        back.memory_bytes = p.sandbox.memory_bytes;
        back.host_calls = p.sandbox.host_calls;
        assert_eq!(back, p.sandbox);
    }

    #[test]
    fn the_page_text_lists_exactly_the_changed_values() {
        let p = Policy::strict();
        assert!(describe(&p, SafetyLevel::Sandboxed).is_empty());
        assert_eq!(describe(&p, SafetyLevel::Trusted).len(), 3);
        let owner = describe(&p, SafetyLevel::Owner);
        assert_eq!(owner.len(), 4);
        assert!(owner.last().unwrap().contains("origins you listed"));
    }

    #[test]
    fn words_round_trip() {
        for l in [
            SafetyLevel::Sandboxed,
            SafetyLevel::Trusted,
            SafetyLevel::Owner,
        ] {
            assert_eq!(SafetyLevel::parse(l.word()), Some(l));
        }
        assert_eq!(SafetyLevel::parse("root"), None);
    }
}
