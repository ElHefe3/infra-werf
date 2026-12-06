//! What the interface sees of plugin jobs (S12/F24/T049): runs, the owner's
//! confirmations and each server's jobs. The engine is in the desktop shell
//! (`workspace/jobs.rs`); the rules are in `plugin_host` and D061.
use crate::plugin::{JobControl, JobTarget};
use crate::plugin_host::JobEntry;
use crate::plugin_sandbox::SandboxOutcome;
use crate::{CONTRACT_VERSION, ServerId};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::{Config, TS};

/// How long a run waits for the owner's answer before the action is refused.
pub const ASK_TIMEOUT_SECONDS: u64 = 5 * 60;
/// Longest a run may take, waiting for the owner included.
pub const RUN_DEADLINE_SECONDS: u64 = 10 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum JobRunState {
    Running,
    Done,
    Failed,
    Cancelled,
}

/// What became of one action a run asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct JobActionRecord {
    pub action_id: String,
    pub workload: String,
    /// `done`, `failed`, `declined`, `refused` or `unknown`.
    pub outcome: String,
    pub message: String,
}

/// One run of a job, for the Plugin data tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct JobRunView {
    pub run_id: String,
    pub plugin_id: String,
    pub contribution_id: String,
    pub server_id: ServerId,
    /// Started by the owner (true) or by a schedule.
    pub attended: bool,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub state: JobRunState,
    pub outcome: Option<SandboxOutcome>,
    pub actions: Vec<JobActionRecord>,
    /// What a finished run found that needs the owner's attention, read
    /// from its result (plugin API v3). Separate from success or failure:
    /// a run with findings is done, and its schedule keeps running.
    pub findings: Vec<JobFinding>,
    /// A one-line summary of what the run read, for the overview across
    /// servers, read from its result (plugin API v3, T078).
    pub summary: Option<String>,
}

/// One thing a job found that needs the owner's attention (T057).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct JobFinding {
    /// A short reason, as the job wrote it, without control characters.
    pub reason: String,
}

/// The most findings kept from one run; more are summed up in one line.
pub const MAX_FINDINGS: usize = 20;
/// The longest reason kept, in characters.
pub const MAX_FINDING_CHARS: usize = 160;

/// The longest summary kept, in characters.
pub const MAX_SUMMARY_CHARS: usize = 160;

/// The `summary` text in a finished run's result: one line for the overview
/// across servers, such as "5 pending · 0 security fixes · reboot due". Only
/// from plugin API v3; control characters become spaces and it is cut to
/// [`MAX_SUMMARY_CHARS`] (T078).
pub fn summary(api_version: u32, result: Option<&Value>) -> Option<String> {
    if api_version < crate::plugin::FINDINGS_API_VERSION {
        return None;
    }
    let text: String = result?
        .get("summary")?
        .as_str()?
        .trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_SUMMARY_CHARS)
        .collect();
    (!text.trim().is_empty()).then_some(text)
}

/// Whether a run's results are stale: older than the job's schedule allows
/// (its interval plus five minutes), or, for a job without a schedule, older
/// than the 15 minutes after which any observation is stale (T078).
pub fn stale(
    finished_at: &str,
    schedule: Option<&crate::plugin_host::JobSchedule>,
    now: chrono::DateTime<chrono::Utc>,
) -> bool {
    let Ok(at) = crate::observation_time(finished_at, now) else {
        return true;
    };
    let limit = match schedule {
        Some(schedule) => {
            crate::plugin_host::schedule_minute() * (schedule.every_minutes as i32 + 5)
        }
        None => chrono::Duration::seconds(crate::STALE_AFTER_SECONDS),
    };
    now.signed_duration_since(at) > limit
}

/// The findings in a finished run's result. Only a job whose plugin declares
/// plugin API v3 or newer has them, so an older plugin's result means what it
/// always did. The result's `findings` is a list of `{"reason": "..."}`;
/// anything else in it is ignored, empty reasons are skipped, reasons are
/// cut to [`MAX_FINDING_CHARS`], and past [`MAX_FINDINGS`] the rest are
/// counted in a last line.
pub fn findings(api_version: u32, result: Option<&Value>) -> Vec<JobFinding> {
    if api_version < crate::plugin::FINDINGS_API_VERSION {
        return Vec::new();
    }
    let Some(list) = result
        .and_then(|result| result.get("findings"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let reasons: Vec<String> = list
        .iter()
        .filter_map(|item| item.get("reason").and_then(Value::as_str))
        .map(|reason| {
            reason
                .trim()
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .take(MAX_FINDING_CHARS)
                .collect::<String>()
        })
        .filter(|reason| !reason.trim().is_empty())
        .collect();
    let mut kept: Vec<JobFinding> = reasons
        .iter()
        .take(MAX_FINDINGS)
        .map(|reason| JobFinding {
            reason: reason.clone(),
        })
        .collect();
    if reasons.len() > MAX_FINDINGS {
        let more = reasons.len() - MAX_FINDINGS + 1;
        kept.truncate(MAX_FINDINGS - 1);
        kept.push(JobFinding {
            reason: format!("{more} more findings were not kept."),
        });
    }
    kept
}

/// One job's latest finished run on one server, for the overview across
/// servers. Listed only where the owner allows the job right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct JobFindingsView {
    pub server_id: ServerId,
    pub server_name: String,
    pub plugin_id: String,
    pub plugin_name: String,
    pub contribution_id: String,
    pub title: String,
    pub run_id: String,
    pub state: JobRunState,
    pub attended: bool,
    pub finished_at: String,
    pub findings: Vec<JobFinding>,
    /// The run's one-line summary, if its plugin gives one (T078).
    pub summary: Option<String>,
    /// Older than the job's schedule allows: shown, but not as current (T078).
    pub stale: bool,
}

/// Every allowed job's latest finished run, across servers (T057). Read
/// from memory only: it runs nothing and contacts no server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct FindingsState {
    pub contract_version: u32,
    pub entries: Vec<JobFindingsView>,
}

impl FindingsState {
    pub fn new(mut entries: Vec<JobFindingsView>) -> Self {
        // Findings first, then by server and job.
        entries.sort_by(|a, b| {
            a.findings
                .is_empty()
                .cmp(&b.findings.is_empty())
                .then_with(|| a.server_name.cmp(&b.server_name))
                .then_with(|| a.title.cmp(&b.title))
        });
        Self {
            contract_version: CONTRACT_VERSION,
            entries,
        }
    }
}

/// What InfraWerf shows the owner before a job's action runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct JobAsk {
    pub id: String,
    pub run_id: String,
    pub plugin_name: String,
    pub server_name: String,
    pub job_title: String,
    pub action_title: String,
    pub effect: String,
    pub control: JobControl,
    pub target: JobTarget,
    pub workload: String,
    /// The workload needs sudo: the owner types the password, which is used
    /// for this action only and never kept.
    pub requires_sudo: bool,
}

/// A server's jobs, with each one's latest run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct JobsState {
    pub contract_version: u32,
    pub server_id: ServerId,
    pub jobs: Vec<JobEntry>,
    pub runs: Vec<JobRunView>,
}

impl JobsState {
    pub fn new(server_id: ServerId, jobs: Vec<JobEntry>, runs: Vec<JobRunView>) -> Self {
        Self {
            contract_version: CONTRACT_VERSION,
            server_id,
            jobs,
            runs,
        }
    }
}

pub fn typescript_contracts(config: &Config) -> String {
    [
        JobRunState::decl(config),
        JobActionRecord::decl(config),
        JobRunView::decl(config),
        JobAsk::decl(config),
        JobsState::decl(config),
        JobFinding::decl(config),
        JobFindingsView::decl(config),
        FindingsState::decl(config),
    ]
    .into_iter()
    .map(|d| format!("export {d}\n"))
    .collect()
}
