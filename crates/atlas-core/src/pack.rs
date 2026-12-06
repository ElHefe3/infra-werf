//! Declarative pack commands (S12/F21/T043).
//!
//! A pack is plugin content made only of data: a contribution at the
//! `collector` or `health_check` point may carry one read-only command and
//! say how to read its output. This module turns such a command into the
//! exact argument vector to run and turns the bounded output into a small,
//! typed result. It runs nothing itself: the command goes through the same
//! authenticated, host-pinned session and operation broker as a built-in
//! collector (`FileService::run_pack_command`), after the owner's grants
//! were checked (`Store::plugin_begin_run`).
//!
//! Raw output never leaves the core. Only the extracted values do, each
//! stripped of control characters and cut to a fixed length.
use crate::plugin::{Extractor, PackCommand, ParameterSource, Separator};
use crate::workloads::{WorkloadIdentity, WorkloadKind};
use crate::{AtlasError, CONTRACT_VERSION, ErrorCode, ServerId};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use ts_rs::{Config, TS};

/// Rows kept from a table; further rows are dropped and `truncated` is set.
pub const MAX_PACK_ROWS: usize = 100;
/// Characters kept from one extracted value.
pub const MAX_PACK_VALUE_CHARS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PackOutcome {
    /// The command ran and its output was read.
    Ok,
    /// The command ended with a failure status.
    CommandFailed,
    /// The command ran but the output did not hold what the pack describes.
    Unreadable,
    /// The output was larger than the limit for a built-in collector.
    OutputLimit,
    /// The command ran longer than the limit for a built-in collector.
    TimedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PackHealth {
    Healthy,
    Unhealthy,
    /// The check could not be read, so nothing is claimed either way.
    Unknown,
}

/// What was read from one run of a pack command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackResult {
    pub outcome: PackOutcome,
    /// A single value, from a `line` or `json` extractor.
    pub value: Option<String>,
    /// Column names, from a `table` extractor.
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// More rows existed than are kept.
    pub truncated: bool,
    /// Set for a health check only.
    pub health: Option<PackHealth>,
}

impl PackResult {
    /// A result for a run that produced nothing readable.
    pub fn failed(command: &PackCommand, outcome: PackOutcome) -> Self {
        Self {
            outcome,
            value: None,
            columns: Vec::new(),
            rows: Vec::new(),
            truncated: false,
            health: command.healthy.as_ref().map(|_| PackHealth::Unknown),
        }
    }
}

/// One observation from a pack command, as shown for a server. It is held
/// in memory for this run of InfraWerf only and is never written to disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackObservation {
    /// When InfraWerf read the result, on this PC's clock.
    pub observed_at: String,
    /// False once the observation is older than the staleness limit.
    pub fresh: bool,
    /// Which plugin contribution produced it, as `plugin-id.contribution`.
    pub source: String,
    /// Binding of the authenticated SSH profile and host key it came through.
    pub source_binding: String,
    /// Parameter name to the discovered workload it was run for.
    pub parameters: BTreeMap<String, String>,
    pub result: PackResult,
}

/// A parameter of a pack command with the discovered values it may take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackParameterView {
    pub name: String,
    pub source: ParameterSource,
    /// Workloads from the server's saved inventory that may be chosen.
    pub choices: Vec<PackChoice>,
}

/// One discovered workload a parameter may be set to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackChoice {
    /// The workload's ID; this is what a run is given, never a name.
    pub id: String,
    pub name: String,
}

/// The discovered workloads a parameter may be set to: supported ones of
/// the right kind whose name is a safe argument. A `service` is a
/// system-scope systemd unit.
fn candidates(
    source: ParameterSource,
    workloads: &[WorkloadIdentity],
) -> impl Iterator<Item = &WorkloadIdentity> {
    workloads.iter().filter(move |w| {
        let kind = match source {
            ParameterSource::Service => w.kind == WorkloadKind::Service && w.scope == "system",
            ParameterSource::UserService => w.kind == WorkloadKind::Service && w.scope == "user",
            ParameterSource::Container => w.kind == WorkloadKind::Container,
        };
        kind && w.supported && safe_argument(&w.name) && !w.name.starts_with('-')
    })
}

/// The workloads a parameter may take, from saved inventory. A run checks
/// the chosen ID again against what its own authenticated session found.
pub fn choices(source: ParameterSource, workloads: &[WorkloadIdentity]) -> Vec<PackChoice> {
    candidates(source, workloads)
        .map(|w| PackChoice {
            id: w.id.clone(),
            name: w.name.clone(),
        })
        .collect()
}

/// One pack command available on a server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackCommandView {
    pub plugin_id: String,
    pub plugin_name: String,
    pub contribution_id: String,
    pub title: String,
    pub health_check: bool,
    /// The exact command, with `{name}` where a parameter goes.
    pub argv: Vec<String>,
    pub parameters: Vec<PackParameterView>,
    /// Set when the pack presents this table's rows as workloads of a kind
    /// named by `title`.
    pub workload_kind: Option<crate::plugin::PackWorkloadKind>,
    /// The newest result, whatever it was run for; the first of `results`.
    pub observation: Option<PackObservation>,
    /// The latest result for each set of parameters it was run with, newest
    /// first, at most [`RESULTS_PER_COMMAND`] (T056).
    pub results: Vec<PackObservation>,
}

/// Whether the program ran normally: exit code 0, or one of the command's
/// `ok_exit_codes` (T082). A run that timed out or printed too much never
/// gets here.
pub fn ran_normally(command: &PackCommand, success: bool, exit_code: Option<i32>) -> bool {
    success || exit_code.is_some_and(|code| command.ok_exit_codes.contains(&code))
}

/// The most results kept for one command on one server: one for each set of
/// parameters it was run with. Older ones are dropped. They are held in
/// memory only, like every pack result (T056).
pub const RESULTS_PER_COMMAND: usize = 32;

/// Keep `observation` as the latest result for its parameters: it replaces
/// an older result for the same parameters, goes first, and the oldest
/// results beyond [`RESULTS_PER_COMMAND`] are dropped.
pub fn remember(results: &mut Vec<PackObservation>, observation: PackObservation) {
    results.retain(|kept| kept.parameters != observation.parameters);
    results.insert(0, observation);
    results.truncate(RESULTS_PER_COMMAND);
}

/// What a pack badge says about one server. A small fixed set: a pack
/// chooses which observation a badge shows, never how a state looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PackBadgeState {
    /// A fresh health check that read a healthy value.
    Healthy,
    /// A fresh health check that read any other value.
    Unhealthy,
    /// A fresh collector value; it is shown and not judged.
    Value,
    /// The observation is older than the staleness limit.
    Stale,
    /// Not read since InfraWerf started, or the last run read nothing.
    Unknown,
}

/// The state a badge shows for one observation, and the value beside it.
/// A stale badge keeps the old value so the owner can see what it was.
pub fn badge_state(observation: Option<&PackObservation>) -> (PackBadgeState, Option<String>) {
    let Some(observation) = observation else {
        return (PackBadgeState::Unknown, None);
    };
    let value = observation.result.value.clone();
    if !observation.fresh {
        return (PackBadgeState::Stale, value);
    }
    match (observation.result.health, &value) {
        (Some(PackHealth::Healthy), _) => (PackBadgeState::Healthy, value),
        (Some(PackHealth::Unhealthy), _) => (PackBadgeState::Unhealthy, value),
        (None, Some(_)) if observation.result.outcome == PackOutcome::Ok => {
            (PackBadgeState::Value, value)
        }
        _ => (PackBadgeState::Unknown, None),
    }
}

/// One pack badge on one server's card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackBadgeView {
    pub server_id: ServerId,
    pub plugin_id: String,
    pub plugin_name: String,
    pub contribution_id: String,
    pub title: String,
    pub state: PackBadgeState,
    pub value: Option<String>,
    /// When the observation was read; absent if there is none.
    pub observed_at: Option<String>,
}

/// A relationship kind from an enabled plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackRelationshipKindView {
    pub plugin_id: String,
    pub plugin_name: String,
    pub contribution_id: String,
    pub title: String,
    pub line: crate::plugin::LineStyle,
    pub color: crate::plugin::KindColor,
    /// Servers the owner allowed this plugin on. The kind can be chosen for
    /// a relationship only when both of its servers are listed.
    pub server_ids: Vec<ServerId>,
}

/// What packs add to the map: badges and relationship kinds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackMapState {
    pub contract_version: u32,
    pub badges: Vec<PackBadgeView>,
    pub relationship_kinds: Vec<PackRelationshipKindView>,
    /// Allowed jobs whose latest run found something that needs the
    /// owner's attention, to mark their server's card (T057).
    pub attention: Vec<crate::plugin_jobs::JobFindingsView>,
}

/// An application a pack names, allowed on one server. It is always on the
/// server's own localhost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackAppView {
    pub plugin_id: String,
    pub plugin_name: String,
    pub contribution_id: String,
    pub title: String,
    pub port: u16,
    pub path: String,
}

/// Every pack application the owner allowed on one server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackAppsState {
    pub contract_version: u32,
    pub server_id: ServerId,
    pub apps: Vec<PackAppView>,
}

/// Every pack command the owner allowed on one server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PackServerState {
    pub contract_version: u32,
    pub server_id: ServerId,
    pub commands: Vec<PackCommandView>,
}

impl PackServerState {
    pub fn new(server_id: ServerId, commands: Vec<PackCommandView>) -> Self {
        Self {
            contract_version: CONTRACT_VERSION,
            server_id,
            commands,
        }
    }
}

fn denied() -> AtlasError {
    AtlasError::new(ErrorCode::Denied)
}

/// Characters an argument may hold, whether written by the pack or filled in
/// from discovery. None of them means anything to a shell.
pub fn safe_argument(value: &str) -> bool {
    crate::policy::current().packs.safe_argument(value)
}

/// The parameter an argument stands for, when it is exactly `{name}`.
pub fn placeholder(argument: &str) -> Option<&str> {
    argument.strip_prefix('{')?.strip_suffix('}')
}

/// A parameter inside an argument: fixed text before and after it, and an
/// optional derived form, as in `--unit={unit}` or `{unit:stem}.timer`
/// (T055). The manifest check allows only the `stem` form, safe text
/// around it and one parameter per argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot<'a> {
    pub prefix: &'a str,
    pub name: &'a str,
    pub form: Option<&'a str>,
    pub suffix: &'a str,
}

/// The parameter in an argument, if it holds `{...}`.
pub fn slot(argument: &str) -> Option<Slot<'_>> {
    let open = argument.find('{')?;
    let close = open + argument[open..].find('}')?;
    let inner = &argument[open + 1..close];
    let (name, form) = match inner.split_once(':') {
        Some((name, form)) => (name, Some(form)),
        None => (inner, None),
    };
    Some(Slot {
        prefix: &argument[..open],
        name,
        form,
        suffix: &argument[close + 1..],
    })
}

/// A unit's stem: its name without the last `.suffix`, as `lab-backup`
/// from `lab-backup.service`. A name without a dot is its own stem.
pub fn stem(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem,
        _ => name,
    }
}

/// The argument vector to run. Each parameter value is the ID of a workload
/// that this authenticated session discovered; anything else is refused.
/// Returns the vector and, per parameter, the workload's name for display.
pub fn resolve(
    command: &PackCommand,
    values: &BTreeMap<String, String>,
    workloads: &[WorkloadIdentity],
) -> Result<(Vec<String>, BTreeMap<String, String>), AtlasError> {
    if values.len() != command.parameters.len() {
        return Err(denied());
    }
    let mut names = BTreeMap::new();
    for parameter in &command.parameters {
        let id = values.get(&parameter.name).ok_or_else(denied)?;
        let found = candidates(parameter.source, workloads)
            .find(|w| w.id == *id)
            .ok_or_else(denied)?;
        names.insert(parameter.name.clone(), found.name.clone());
    }
    let mut argv = Vec::with_capacity(command.argv.len());
    for argument in &command.argv {
        match slot(argument) {
            Some(slot) => {
                let value = names.get(slot.name).ok_or_else(denied)?;
                let value = match slot.form {
                    None => value.as_str(),
                    Some("stem") => stem(value),
                    Some(_) => return Err(denied()),
                };
                // The composed argument is still a safe argument, and a
                // value at its start still cannot read as an option.
                let composed = format!("{}{value}{}", slot.prefix, slot.suffix);
                if !safe_argument(&composed) || (slot.prefix.is_empty() && value.starts_with('-')) {
                    return Err(denied());
                }
                argv.push(composed);
            }
            None => argv.push(argument.clone()),
        }
    }
    Ok((argv, names))
}

fn clean(value: &str) -> String {
    value
        .trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_PACK_VALUE_CHARS)
        .collect()
}

fn json_path<'a>(mut value: &'a Value, path: &str) -> Option<&'a Value> {
    for segment in path.split('.') {
        let (name, indexes) = match segment.find('[') {
            Some(at) => (&segment[..at], &segment[at..]),
            None => (segment, ""),
        };
        if !name.is_empty() {
            value = value.as_object()?.get(name)?;
        }
        for index in indexes.split_terminator(']') {
            let index: usize = index.strip_prefix('[')?.parse().ok()?;
            value = value.as_array()?.get(index)?;
        }
    }
    Some(value)
}

/// Read a finished command's output as the pack describes it.
pub fn interpret(command: &PackCommand, success: bool, stdout: &str) -> PackResult {
    // A collector needs the command to succeed. A health check is judged by
    // what the command printed, because status commands such as
    // `systemctl is-active` report "inactive" with a failure status.
    if !success && command.healthy.is_none() {
        return PackResult::failed(command, PackOutcome::CommandFailed);
    }
    let mut result = PackResult::failed(command, PackOutcome::Ok);
    match &command.extract {
        Extractor::Line { line } => {
            let wanted = usize::from(line.unwrap_or(1).max(1)) - 1;
            result.value = stdout
                .lines()
                .nth(wanted)
                .map(clean)
                .filter(|v| !v.is_empty());
        }
        Extractor::Json { path } => {
            result.value = serde_json::from_str::<Value>(stdout)
                .ok()
                .as_ref()
                .and_then(|value| json_path(value, path))
                .and_then(|value| match value {
                    Value::String(text) => Some(clean(text)),
                    Value::Number(number) => Some(number.to_string()),
                    Value::Bool(flag) => Some(flag.to_string()),
                    _ => None,
                })
                .filter(|v| !v.is_empty());
        }
        Extractor::Table {
            columns,
            skip_lines,
            separator,
        } => {
            let count = columns.len();
            result.columns = columns.clone();
            for line in stdout
                .lines()
                .skip(usize::from(skip_lines.unwrap_or(0)))
                .filter(|line| !line.trim().is_empty())
            {
                let cells: Vec<String> = match separator.unwrap_or(Separator::Whitespace) {
                    Separator::Tab => line.splitn(count, '\t').map(clean).collect(),
                    Separator::Comma => line.splitn(count, ',').map(clean).collect(),
                    Separator::Whitespace => {
                        // The last column takes the rest of the line.
                        let mut rest = line.trim();
                        let mut cells = Vec::new();
                        while cells.len() + 1 < count {
                            match rest.split_once(char::is_whitespace) {
                                Some((cell, tail)) => {
                                    cells.push(clean(cell));
                                    rest = tail.trim_start();
                                }
                                None => break,
                            }
                        }
                        cells.push(clean(rest));
                        cells
                    }
                };
                // A line with too few cells is not a row of this table.
                if cells.len() != count {
                    result.columns.clear();
                    result.rows.clear();
                    result.outcome = PackOutcome::Unreadable;
                    return result;
                }
                if result.rows.len() == MAX_PACK_ROWS {
                    result.truncated = true;
                    break;
                }
                result.rows.push(cells);
            }
        }
    }
    let single = !matches!(command.extract, Extractor::Table { .. });
    if single && result.value.is_none() {
        result.outcome = if success {
            PackOutcome::Unreadable
        } else {
            PackOutcome::CommandFailed
        };
    }
    if let Some(healthy) = &command.healthy {
        result.health = Some(match &result.value {
            Some(value) if healthy.contains(value) => PackHealth::Healthy,
            Some(_) => PackHealth::Unhealthy,
            None => PackHealth::Unknown,
        });
    }
    result
}

pub fn typescript_contracts(config: &Config) -> String {
    [
        ParameterSource::decl(config),
        Separator::decl(config),
        Extractor::decl(config),
        crate::plugin::PackParameter::decl(config),
        PackCommand::decl(config),
        crate::plugin::PackWorkloadKind::decl(config),
        crate::plugin::PackApp::decl(config),
        crate::plugin::PackBadge::decl(config),
        crate::plugin::LineStyle::decl(config),
        crate::plugin::KindColor::decl(config),
        crate::plugin::PackRelationship::decl(config),
        crate::plugin::PluginViewSpec::decl(config),
        crate::plugin::JobControl::decl(config),
        crate::plugin::JobTarget::decl(config),
        crate::plugin::JobAction::decl(config),
        crate::plugin::JobSpec::decl(config),
        PackOutcome::decl(config),
        PackHealth::decl(config),
        PackResult::decl(config),
        PackObservation::decl(config),
        PackChoice::decl(config),
        PackParameterView::decl(config),
        PackCommandView::decl(config),
        PackServerState::decl(config),
        PackBadgeState::decl(config),
        PackBadgeView::decl(config),
        PackRelationshipKindView::decl(config),
        PackMapState::decl(config),
        PackAppView::decl(config),
        PackAppsState::decl(config),
    ]
    .into_iter()
    .map(|d| format!("export {d}\n"))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observed(at: &str, unit: Option<&str>, value: &str) -> PackObservation {
        PackObservation {
            observed_at: at.into(),
            fresh: true,
            source: "backups.last-result".into(),
            source_binding: "binding".into(),
            parameters: unit
                .map(|unit| BTreeMap::from([("unit".to_owned(), unit.to_owned())]))
                .unwrap_or_default(),
            result: PackResult {
                outcome: PackOutcome::Ok,
                value: Some(value.into()),
                columns: Vec::new(),
                rows: Vec::new(),
                truncated: false,
                health: None,
            },
        }
    }

    #[test]
    fn one_result_is_kept_per_workload_newest_first_within_the_bound() {
        let mut results = Vec::new();
        remember(&mut results, observed("1", Some("a.service"), "success"));
        remember(&mut results, observed("2", Some("b.service"), "failed"));
        remember(&mut results, observed("3", Some("c.service"), "success"));
        // Three backups, three results, the newest first.
        let order: Vec<_> = results.iter().map(|r| r.observed_at.as_str()).collect();
        assert_eq!(order, ["3", "2", "1"]);
        // Running one again replaces its old result and moves it first.
        remember(&mut results, observed("4", Some("a.service"), "failed"));
        let order: Vec<_> = results
            .iter()
            .map(|r| (r.observed_at.as_str(), r.result.value.as_deref().unwrap()))
            .collect();
        assert_eq!(order, [("4", "failed"), ("3", "success"), ("2", "failed")]);
        // Past the bound, the oldest go.
        for n in 0..RESULTS_PER_COMMAND + 5 {
            remember(
                &mut results,
                observed(&format!("x{n}"), Some(&format!("u{n}.service")), "success"),
            );
        }
        assert_eq!(results.len(), RESULTS_PER_COMMAND);
        assert_eq!(
            results[0].observed_at,
            format!("x{}", RESULTS_PER_COMMAND + 4)
        );
        assert!(results.iter().all(|r| r.observed_at.starts_with('x')));
        // A command without parameters keeps exactly one result.
        let mut single = Vec::new();
        remember(&mut single, observed("1", None, "running"));
        remember(&mut single, observed("2", None, "degraded"));
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].result.value.as_deref(), Some("degraded"));
    }

    fn command(extract: Extractor, healthy: Option<&[&str]>) -> PackCommand {
        PackCommand {
            argv: vec!["systemctl".into(), "is-active".into(), "{unit}".into()],
            parameters: vec![crate::plugin::PackParameter {
                name: "unit".into(),
                source: ParameterSource::Service,
            }],
            extract,
            healthy: healthy.map(|v| v.iter().map(|s| (*s).to_owned()).collect()),
            ok_exit_codes: Vec::new(),
        }
    }

    #[test]
    fn a_parameter_inside_an_argument_and_its_stem_are_composed_safely() {
        let mut timer = command(Extractor::Line { line: None }, None);
        timer.argv = vec![
            "systemctl".into(),
            "show".into(),
            "--property=NextElapseUSecRealtime".into(),
            "{unit:stem}.timer".into(),
            "--unit={unit}".into(),
        ];
        let found = [
            workload(
                "wl1_a",
                WorkloadKind::Service,
                "system",
                "lab-backup.service",
            ),
            workload("wl1_u", WorkloadKind::Service, "user", "sync.service"),
        ];
        let with = |id: &str| BTreeMap::from([("unit".to_owned(), id.to_owned())]);
        let (argv, _) = resolve(&timer, &with("wl1_a"), &found).unwrap();
        assert_eq!(argv[3..], ["lab-backup.timer", "--unit=lab-backup.service"]);
        assert_eq!(stem("a.b.service"), "a.b");
        assert_eq!(stem("plain"), "plain");
        assert_eq!(stem(".hidden"), ".hidden");
        // A user service is offered only to a user_service parameter.
        assert!(resolve(&timer, &with("wl1_u"), &found).is_err());
        timer.parameters[0].source = ParameterSource::UserService;
        let (argv, names) = resolve(&timer, &with("wl1_u"), &found).unwrap();
        assert_eq!(argv[3], "sync.timer");
        assert_eq!(names["unit"], "sync.service");
        assert!(resolve(&timer, &with("wl1_a"), &found).is_err());
        assert_eq!(choices(ParameterSource::UserService, &found).len(), 1);
        // The slot parser sees text, name and form.
        let s = slot("--unit={unit:stem}.timer").unwrap();
        assert_eq!(
            (s.prefix, s.name, s.form, s.suffix),
            ("--unit=", "unit", Some("stem"), ".timer")
        );
        assert_eq!(slot("plain"), None);
    }

    #[test]
    fn listed_exit_codes_mean_the_program_ran_normally() {
        let mut checkupdates = command(Extractor::Line { line: None }, None);
        checkupdates.ok_exit_codes = vec![2];
        // Exit 2 with no output: nothing pending, read as usual.
        assert!(ran_normally(&checkupdates, false, Some(2)));
        let nothing = interpret(
            &checkupdates,
            ran_normally(&checkupdates, false, Some(2)),
            "",
        );
        assert_ne!(nothing.outcome, PackOutcome::CommandFailed);
        // Exit 1 still fails, as does a run with no exit code.
        assert!(!ran_normally(&checkupdates, false, Some(1)));
        assert!(!ran_normally(&checkupdates, false, None));
        assert_eq!(
            interpret(&checkupdates, false, "").outcome,
            PackOutcome::CommandFailed
        );
        // Without the list, only 0 is success.
        let plain = command(Extractor::Line { line: None }, None);
        assert!(!ran_normally(&plain, false, Some(2)));
        assert!(ran_normally(&plain, true, Some(0)));
    }

    #[test]
    fn a_line_is_read_and_judged_against_the_healthy_values() {
        let check = command(Extractor::Line { line: None }, Some(&["active"]));
        let healthy = interpret(&check, true, "active\n");
        assert_eq!(healthy.value.as_deref(), Some("active"));
        assert_eq!(healthy.health, Some(PackHealth::Healthy));
        assert_eq!(
            interpret(&check, true, "failed\n").health,
            Some(PackHealth::Unhealthy)
        );
        // No output and a failed command claim nothing either way.
        let empty = interpret(&check, true, "");
        assert_eq!(empty.outcome, PackOutcome::Unreadable);
        assert_eq!(empty.health, Some(PackHealth::Unknown));
        // A status command that fails but says why is judged by its word;
        // one that fails silently claims nothing.
        let inactive = interpret(&check, false, "inactive\n");
        assert_eq!(inactive.outcome, PackOutcome::Ok);
        assert_eq!(inactive.health, Some(PackHealth::Unhealthy));
        let silent = interpret(&check, false, "");
        assert_eq!(silent.outcome, PackOutcome::CommandFailed);
        assert_eq!(silent.health, Some(PackHealth::Unknown));
        // A collector's failed command yields nothing at all.
        let reader = command(Extractor::Line { line: None }, None);
        let failed = interpret(&reader, false, "partial\n");
        assert_eq!(failed.outcome, PackOutcome::CommandFailed);
        assert_eq!(failed.value, None);
    }

    fn workload(id: &str, kind: WorkloadKind, scope: &str, name: &str) -> WorkloadIdentity {
        WorkloadIdentity {
            id: id.into(),
            kind,
            scope: scope.into(),
            runtime: String::new(),
            name: name.into(),
            reported_state: String::new(),
            reported_detail: String::new(),
            supported: true,
        }
    }

    #[test]
    fn a_parameter_takes_only_a_workload_this_session_discovered() {
        let check = command(Extractor::Line { line: None }, Some(&["active"]));
        let found = [
            workload("wl1_a", WorkloadKind::Service, "system", "nginx.service"),
            workload("wl1_b", WorkloadKind::Service, "user", "sync.service"),
            workload("wl1_c", WorkloadKind::Container, "system", "db"),
            workload("wl1_d", WorkloadKind::Service, "system", "-rf"),
            workload("wl1_e", WorkloadKind::Service, "system", "a;reboot"),
        ];
        let with = |id: &str| BTreeMap::from([("unit".to_owned(), id.to_owned())]);
        let (argv, names) = resolve(&check, &with("wl1_a"), &found).unwrap();
        assert_eq!(argv, ["systemctl", "is-active", "nginx.service"]);
        assert_eq!(names["unit"], "nginx.service");
        assert_eq!(choices(ParameterSource::Service, &found).len(), 1);
        // A name instead of an ID, an unknown ID, the wrong kind or scope,
        // and names that are not safe arguments are all refused.
        for id in [
            "nginx.service",
            "wl1_zz",
            "wl1_b",
            "wl1_c",
            "wl1_d",
            "wl1_e",
        ] {
            assert!(resolve(&check, &with(id), &found).is_err(), "{id}");
        }
        // Missing, extra and misnamed values are refused.
        assert!(resolve(&check, &BTreeMap::new(), &found).is_err());
        let extra = BTreeMap::from([
            ("unit".to_owned(), "wl1_a".to_owned()),
            ("other".to_owned(), "wl1_a".to_owned()),
        ]);
        assert!(resolve(&check, &extra, &found).is_err());
        let misnamed = BTreeMap::from([("other".to_owned(), "wl1_a".to_owned())]);
        assert!(resolve(&check, &misnamed, &found).is_err());
    }

    #[test]
    fn values_lose_control_characters_and_are_cut_to_length() {
        let reader = command(Extractor::Line { line: Some(2) }, None);
        let long = "x".repeat(500);
        let result = interpret(&reader, true, &format!("first\n\u{1b}[31m{long}\n"));
        let value = result.value.unwrap();
        assert_eq!(value.chars().count(), MAX_PACK_VALUE_CHARS);
        assert!(!value.chars().any(char::is_control));
    }

    #[test]
    fn a_table_keeps_named_columns_bounded_rows_and_refuses_short_lines() {
        let table = command(
            Extractor::Table {
                columns: vec!["filesystem".into(), "used".into(), "mounted_on".into()],
                skip_lines: Some(1),
                separator: None,
            },
            None,
        );
        let result = interpret(
            &table,
            true,
            "Filesystem Use% Mounted on\n/dev/sda1  41%  /\n/dev/sdb1  87%  /srv/media library\n",
        );
        assert_eq!(result.outcome, PackOutcome::Ok);
        assert_eq!(result.rows[0], ["/dev/sda1", "41%", "/"]);
        assert_eq!(result.rows[1], ["/dev/sdb1", "87%", "/srv/media library"]);
        assert_eq!(
            interpret(&table, true, "header\nonly-one-cell\n").outcome,
            PackOutcome::Unreadable
        );
        let many: String = (0..150).map(|n| format!("d{n} 1% /m{n}\n")).collect();
        let cut = interpret(&table, true, &format!("header\n{many}"));
        assert_eq!(cut.rows.len(), MAX_PACK_ROWS);
        assert!(cut.truncated);
        let tabbed = command(
            Extractor::Table {
                columns: vec!["a".into(), "b".into()],
                skip_lines: None,
                separator: Some(Separator::Tab),
            },
            None,
        );
        assert_eq!(
            interpret(&tabbed, true, "one two\tthree\n").rows[0],
            ["one two", "three"]
        );
    }

    #[test]
    fn a_json_path_reads_one_scalar_and_nothing_else() {
        let reader = |path: &str| {
            command(
                Extractor::Json {
                    path: path.to_owned(),
                },
                None,
            )
        };
        let text = r#"{"pool":{"state":"ONLINE","disks":[{"errors":0},{"errors":3}]},"ok":true}"#;
        assert_eq!(
            interpret(&reader("pool.state"), true, text)
                .value
                .as_deref(),
            Some("ONLINE")
        );
        assert_eq!(
            interpret(&reader("pool.disks[1].errors"), true, text)
                .value
                .as_deref(),
            Some("3")
        );
        assert_eq!(
            interpret(&reader("ok"), true, text).value.as_deref(),
            Some("true")
        );
        for path in ["pool", "pool.disks[9].errors", "missing"] {
            assert_eq!(
                interpret(&reader(path), true, text).outcome,
                PackOutcome::Unreadable
            );
        }
        assert_eq!(
            interpret(&reader("pool.state"), true, "not json").outcome,
            PackOutcome::Unreadable
        );
    }

    #[test]
    fn a_badge_shows_one_of_five_states_and_keeps_a_stale_value_visible() {
        let observed = |health: Option<PackHealth>,
                        outcome: PackOutcome,
                        value: Option<&str>,
                        fresh: bool| PackObservation {
            observed_at: "2026-11-17T08:00:00Z".into(),
            fresh,
            source: "org.example.pack.check".into(),
            source_binding: "binding".into(),
            parameters: BTreeMap::new(),
            result: PackResult {
                outcome,
                value: value.map(str::to_owned),
                columns: Vec::new(),
                rows: Vec::new(),
                truncated: false,
                health,
            },
        };
        use PackBadgeState::*;
        let cases = [
            (
                Some(observed(
                    Some(PackHealth::Healthy),
                    PackOutcome::Ok,
                    Some("running"),
                    true,
                )),
                (Healthy, Some("running")),
            ),
            (
                Some(observed(
                    Some(PackHealth::Unhealthy),
                    PackOutcome::CommandFailed,
                    Some("degraded"),
                    true,
                )),
                (Unhealthy, Some("degraded")),
            ),
            (
                Some(observed(None, PackOutcome::Ok, Some("6.8.0"), true)),
                (Value, Some("6.8.0")),
            ),
            (
                Some(observed(
                    Some(PackHealth::Healthy),
                    PackOutcome::Ok,
                    Some("running"),
                    false,
                )),
                (Stale, Some("running")),
            ),
            (
                Some(observed(
                    Some(PackHealth::Unknown),
                    PackOutcome::TimedOut,
                    None,
                    true,
                )),
                (Unknown, None),
            ),
            (
                Some(observed(None, PackOutcome::OutputLimit, None, true)),
                (Unknown, None),
            ),
            (None, (Unknown, None)),
        ];
        for (observation, (state, value)) in cases {
            assert_eq!(
                badge_state(observation.as_ref()),
                (state, value.map(str::to_owned)),
                "{observation:?}"
            );
        }
    }
}
