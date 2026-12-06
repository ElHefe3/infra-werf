//! The owner's safety policy (S16 / F29 / T070).
//!
//! Every rule the owner chose to make a setting ([D073]) reads its value from
//! one `Policy`. `Policy::strict()` holds today's values exactly, so nothing
//! changes until the owner changes a value. A value that is missing from a
//! stored policy is the strict one, never a looser one.
//!
//! Rules the owner kept fixed are not here: no host function returns keys,
//! passwords or raw sessions, packs run as argument lists without a shell,
//! protected data is fetched on demand, and lock closes protected sessions.
//! No policy value can change them.
//!
//! The active policy is process-wide and starts strict. Only the owner's
//! gated command (T072) may replace it; a plugin has no way to reach it.
//!
//! [D073]: ../../../agent/discovery/D073-safety-rule-inventory.md
use crate::extensions::{Capability, ExtensionPoint};
use crate::plugin_sandbox::SandboxLimits;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock, RwLock};

pub const POLICY_VERSION: u32 = 1;

/// Manifest and folder limits (R03) and the terminal rule (R04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ManifestPolicy {
    pub max_manifest_bytes: usize,
    pub max_contributions: usize,
    pub max_plugin_folders: usize,
    /// Whether a plugin may list the interactive terminal in its capabilities.
    pub plugin_may_request_terminal: bool,
}

impl Default for ManifestPolicy {
    fn default() -> Self {
        Self {
            max_manifest_bytes: 64 * 1024,
            max_contributions: 64,
            max_plugin_folders: 64,
            plugin_may_request_terminal: false,
        }
    }
}

/// Capabilities an extension point may declare beyond the built-in list (R05).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CapabilityPolicy {
    pub extra: BTreeMap<ExtensionPoint, BTreeSet<Capability>>,
}

impl CapabilityPolicy {
    /// Whether `point` may declare `capability`: the built-in list plus any
    /// extra the owner added.
    pub fn permits(&self, point: ExtensionPoint, capability: Capability) -> bool {
        point.permitted().contains(&capability)
            || self
                .extra
                .get(&point)
                .is_some_and(|extra| extra.contains(&capability))
    }
}

/// Characters a pack-written argument may hold from plugin API v3 (T054),
/// for programs such as systemctl and journalctl that match names.
pub const PATTERN_CHARACTERS: &str = "*?[]";

/// Pack command rules (R06, R07). Packs still run as argument lists with no
/// shell (R08, fixed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PackPolicy {
    /// Program names removed from the forbidden list, by file name.
    pub allowed_programs: BTreeSet<String>,
    pub max_arguments: usize,
    pub max_parameters: usize,
    pub max_argument_chars: usize,
    /// Characters allowed in an argument in addition to letters, digits and
    /// `_ . , : / = + @ % -`. Printable ASCII only: never a space, quote,
    /// backslash or control character, whatever the owner sets.
    pub extra_argument_characters: String,
}

impl Default for PackPolicy {
    fn default() -> Self {
        Self {
            allowed_programs: BTreeSet::new(),
            max_arguments: 16,
            max_parameters: 4,
            max_argument_chars: 200,
            extra_argument_characters: String::new(),
        }
    }
}

impl PackPolicy {
    /// Whether `value` is a safe argument under this policy.
    pub fn safe_argument(&self, value: &str) -> bool {
        self.safe_with(value, b"")
    }

    /// Whether `value` is safe as an argument a pack wrote, which from
    /// plugin API v3 may also hold the match characters `* ? [ ]` (T054).
    /// No shell reads them: the program receives them as text and matches
    /// names itself. A value filled in from discovery never may.
    pub fn safe_pattern_argument(&self, value: &str) -> bool {
        self.safe_with(value, PATTERN_CHARACTERS.as_bytes())
    }

    fn safe_with(&self, value: &str, more: &[u8]) -> bool {
        !value.is_empty()
            && value.chars().count() <= self.max_argument_chars
            && value.bytes().all(|b| {
                b.is_ascii_alphanumeric()
                    || b"_.,:/=+@%-".contains(&b)
                    || more.contains(&b)
                    || self.extra_argument_characters.as_bytes().contains(&b)
            })
    }
}

/// Limits on plugin pages (R11) and what they may reach (R12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ViewPolicy {
    pub max_connections: usize,
    pub max_pending: usize,
    pub max_header_bytes: usize,
    pub max_body_bytes: usize,
    pub max_asset_bytes: u64,
    pub io_timeout_secs: u64,
    /// `https://` origins a page may connect to, for a plugin the owner set
    /// to the owner level. Empty means a page reaches nothing.
    pub owner_level_connect_origins: Vec<String>,
}

impl Default for ViewPolicy {
    fn default() -> Self {
        Self {
            max_connections: 16,
            max_pending: 32,
            max_header_bytes: 16 * 1024,
            max_body_bytes: 64 * 1024,
            max_asset_bytes: 5 * 1024 * 1024,
            io_timeout_secs: 10,
            owner_level_connect_origins: Vec::new(),
        }
    }
}

/// Install limits (R13). Sources and path checks stay fixed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InstallPolicy {
    pub max_archive_bytes: u64,
}

impl Default for InstallPolicy {
    fn default() -> Self {
        Self {
            max_archive_bytes: 5 * 1024 * 1024,
        }
    }
}

/// Schedule bounds (R16).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SchedulePolicy {
    pub min_minutes: u32,
    pub max_minutes: u32,
    pub failure_limit: u32,
}

impl Default for SchedulePolicy {
    fn default() -> Self {
        Self {
            min_minutes: 5,
            max_minutes: 24 * 60,
            failure_limit: 3,
        }
    }
}

/// Budgets for one command (R17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CommandPolicy {
    pub max_output_bytes: usize,
    pub max_duration_secs: u64,
}

impl Default for CommandPolicy {
    fn default() -> Self {
        Self {
            max_output_bytes: 64 * 1024,
            max_duration_secs: 30,
        }
    }
}

/// How far a sudo exception reaches (R18). A plugin never receives a sudo
/// password, each action still asks, and packs still cannot run sudo,
/// whatever this says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ElevationPolicy {
    /// Allow one exception to cover every declared sudo action of a plugin on
    /// one server, instead of one named action.
    pub exception_covers_all_actions: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    pub version: u32,
    pub manifest: ManifestPolicy,
    pub capabilities: CapabilityPolicy,
    pub packs: PackPolicy,
    pub sandbox: SandboxLimits,
    pub view: ViewPolicy,
    pub install: InstallPolicy,
    pub schedule: SchedulePolicy,
    pub commands: CommandPolicy,
    pub elevation: ElevationPolicy,
}

impl Default for Policy {
    fn default() -> Self {
        Self::strict()
    }
}

impl Policy {
    /// Today's values. This is the default and the fallback.
    pub fn strict() -> Self {
        Self {
            version: POLICY_VERSION,
            manifest: ManifestPolicy::default(),
            capabilities: CapabilityPolicy::default(),
            packs: PackPolicy::default(),
            sandbox: SandboxLimits::default(),
            view: ViewPolicy::default(),
            install: InstallPolicy::default(),
            schedule: SchedulePolicy::default(),
            commands: CommandPolicy::default(),
            elevation: ElevationPolicy::default(),
        }
    }

    /// Reads a stored policy. A document that is malformed, from a newer
    /// version, or holds a value that makes no sense is refused; the caller
    /// then keeps the strict policy.
    pub fn from_json(bytes: &[u8]) -> Result<Self, PolicyError> {
        let policy: Policy = serde_json::from_slice(bytes).map_err(|_| PolicyError::Malformed)?;
        policy.check()?;
        Ok(policy)
    }

    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec_pretty(self).expect("a policy always serialises")
    }

    /// Whether every value is usable. Loosening is allowed; nonsense is not.
    pub fn check(&self) -> Result<(), PolicyError> {
        let positive = [
            self.manifest.max_manifest_bytes as u64,
            self.manifest.max_contributions as u64,
            self.manifest.max_plugin_folders as u64,
            self.packs.max_arguments as u64,
            self.packs.max_parameters as u64,
            self.packs.max_argument_chars as u64,
            self.view.max_connections as u64,
            self.view.max_pending as u64,
            self.view.max_header_bytes as u64,
            self.view.max_body_bytes as u64,
            self.view.max_asset_bytes,
            self.view.io_timeout_secs,
            self.install.max_archive_bytes,
            u64::from(self.schedule.min_minutes),
            u64::from(self.schedule.failure_limit),
            self.commands.max_output_bytes as u64,
            self.commands.max_duration_secs,
            self.sandbox.fuel,
            self.sandbox.memory_bytes as u64,
            self.sandbox.recursion_depth as u64,
            u64::from(self.sandbox.host_calls),
            self.sandbox.request_bytes as u64,
            self.sandbox.answer_bytes as u64,
            self.sandbox.log_lines as u64,
            self.sandbox.log_line_chars as u64,
            self.sandbox.result_bytes as u64,
            self.sandbox.module_bytes as u64,
        ];
        if self.version != POLICY_VERSION
            || positive.contains(&0)
            || self.schedule.max_minutes < self.schedule.min_minutes
        {
            return Err(PolicyError::Unusable);
        }
        if !self
            .packs
            .extra_argument_characters
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\'' | b'`' | b'\\'))
        {
            return Err(PolicyError::Unusable);
        }
        if !self
            .view
            .owner_level_connect_origins
            .iter()
            .all(|origin| valid_origin(origin))
        {
            return Err(PolicyError::Unusable);
        }
        Ok(())
    }
}

/// An `https://host[:port]` origin with nothing else in it.
fn valid_origin(origin: &str) -> bool {
    origin.strip_prefix("https://").is_some_and(|rest| {
        !rest.is_empty()
            && rest.len() <= 200
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-.:".contains(&b))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyError {
    Malformed,
    Unusable,
}

/// A policy that can be replaced as a whole and read cheaply.
pub struct PolicyCell(RwLock<Arc<Policy>>);

impl PolicyCell {
    pub fn new(policy: Policy) -> Self {
        Self(RwLock::new(Arc::new(policy)))
    }

    pub fn current(&self) -> Arc<Policy> {
        match self.0.read() {
            Ok(guard) => Arc::clone(&guard),
            Err(poisoned) => Arc::clone(&poisoned.into_inner()),
        }
    }

    /// Replaces the policy after checking it. Only the owner's gated command
    /// calls this on the active cell.
    pub fn replace(&self, policy: Policy) -> Result<(), PolicyError> {
        policy.check()?;
        match self.0.write() {
            Ok(mut guard) => *guard = Arc::new(policy),
            Err(poisoned) => *poisoned.into_inner() = Arc::new(policy),
        }
        Ok(())
    }
}

static ACTIVE: OnceLock<PolicyCell> = OnceLock::new();

fn active() -> &'static PolicyCell {
    ACTIVE.get_or_init(|| PolicyCell::new(Policy::strict()))
}

/// The policy in force. Strict until the owner changes it.
pub fn current() -> Arc<Policy> {
    active().current()
}

/// Puts a checked policy in force. Callers must be the owner's gated
/// command (T072); nothing a plugin can call reaches this.
pub fn set_active(policy: Policy) -> Result<(), PolicyError> {
    active().replace(policy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_is_todays_values() {
        let p = Policy::strict();
        assert_eq!(
            p.manifest.max_manifest_bytes,
            crate::plugin::MAX_MANIFEST_BYTES
        );
        assert_eq!(
            p.manifest.max_contributions,
            crate::plugin::MAX_PLUGIN_CONTRIBUTIONS
        );
        assert_eq!(p.packs.max_arguments, crate::plugin::MAX_PACK_ARGUMENTS);
        assert_eq!(p.packs.max_parameters, crate::plugin::MAX_PACK_PARAMETERS);
        assert_eq!(p.sandbox, SandboxLimits::default());
        assert!(p.check().is_ok());
    }

    #[test]
    fn a_missing_value_is_the_strict_one() {
        let p = Policy::from_json(br#"{"version":1,"schedule":{"min_minutes":1}}"#).unwrap();
        assert_eq!(p.schedule.min_minutes, 1);
        assert_eq!(p.schedule.max_minutes, 24 * 60);
        assert_eq!(p.manifest, ManifestPolicy::default());
        assert_eq!(p.sandbox, SandboxLimits::default());
    }

    #[test]
    fn nonsense_is_refused() {
        for bad in [
            &br#"{"version":2}"#[..],
            br#"{"version":1,"unknown":1}"#,
            br#"{"version":1,"schedule":{"min_minutes":0}}"#,
            br#"{"version":1,"schedule":{"min_minutes":60,"max_minutes":10}}"#,
            br#"{"version":1,"packs":{"extra_argument_characters":"a b"}}"#,
            br#"{"version":1,"packs":{"extra_argument_characters":"'"}}"#,
            br#"{"version":1,"view":{"owner_level_connect_origins":["http://x.example"]}}"#,
            b"not json",
        ] {
            assert!(
                Policy::from_json(bad).is_err(),
                "{}",
                String::from_utf8_lossy(bad)
            );
        }
    }

    #[test]
    fn a_policy_survives_a_round_trip() {
        let mut p = Policy::strict();
        p.packs.extra_argument_characters = "*?[]".into();
        p.packs.allowed_programs.insert("tar".into());
        p.capabilities
            .extra
            .entry(ExtensionPoint::Collector)
            .or_default()
            .insert(Capability::ReadFiles);
        assert_eq!(Policy::from_json(&p.to_json()).unwrap(), p);
    }

    #[test]
    fn extra_capabilities_widen_only_the_named_point() {
        let mut policy = CapabilityPolicy::default();
        assert!(!policy.permits(ExtensionPoint::Collector, Capability::ReadFiles));
        policy
            .extra
            .entry(ExtensionPoint::Collector)
            .or_default()
            .insert(Capability::ReadFiles);
        assert!(policy.permits(ExtensionPoint::Collector, Capability::ReadFiles));
        assert!(!policy.permits(ExtensionPoint::HealthCheck, Capability::ReadFiles));
        assert!(policy.permits(ExtensionPoint::Collector, Capability::SshSession));
    }

    #[test]
    fn argument_rule_follows_the_policy() {
        let mut pack = PackPolicy::default();
        assert!(pack.safe_argument("lab-backup.service"));
        assert!(!pack.safe_argument("lab-*-backup.service"));
        pack.extra_argument_characters = "*".into();
        assert!(pack.safe_argument("lab-*-backup.service"));
        assert!(!pack.safe_argument("a b"));
        pack.max_argument_chars = 5;
        assert!(!pack.safe_argument("longer"));
        // T054: match characters only where a pack wrote the argument.
        let pack = PackPolicy::default();
        assert!(!pack.safe_argument("lab-*-backup.service"));
        assert!(pack.safe_pattern_argument("lab-*-backup.service"));
        assert!(pack.safe_pattern_argument("lab-[ab]-backup?.service"));
        for unsafe_text in ["a b", "a;b", "$(x)", "a|b", "a'b", "~", "{x}", "a!b", "a^b"] {
            assert!(!pack.safe_pattern_argument(unsafe_text), "{unsafe_text}");
        }
    }

    #[test]
    fn the_cell_keeps_strict_until_replaced_and_checks_what_it_takes() {
        let cell = PolicyCell::new(Policy::strict());
        assert_eq!(*cell.current(), Policy::strict());
        let mut bad = Policy::strict();
        bad.schedule.min_minutes = 0;
        assert!(cell.replace(bad).is_err());
        assert_eq!(*cell.current(), Policy::strict());
        let mut loose = Policy::strict();
        loose.schedule.min_minutes = 1;
        cell.replace(loose.clone()).unwrap();
        assert_eq!(*cell.current(), loose);
    }
}
