//! Work in progress and closing while busy (T075).
//!
//! Every workspace operation is admitted under a [`WorkKind`], so the
//! interface can say what InfraWerf is doing and why closing has to wait.
//! Closing never interrupts work silently: the owner chooses to keep the app
//! open, to close when the work is finished, or to stop it and close.
use crate::{AtlasError, ErrorCode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::{Config, TS};

/// What a running operation is, in the owner's terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    /// Something the owner asked for: a save, a file action, a command.
    Request,
    /// A background reachability or service check.
    ReachabilityCheck,
    /// A background SSH check and inventory of a monitored server.
    LiveCheck,
    /// Reading the SSH configuration for new servers, once a minute.
    SshDiscovery,
    /// A plugin job, scheduled or started by the owner.
    PluginJob,
    /// An open files or terminal session.
    OpenSession,
}

impl WorkKind {
    /// Work InfraWerf starts by itself; none of it starts while a close waits.
    pub fn is_background(self) -> bool {
        matches!(
            self,
            WorkKind::ReachabilityCheck | WorkKind::LiveCheck | WorkKind::SshDiscovery
        )
    }
}

/// Whether the owner asked to close while work was running.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum CloseMode {
    #[default]
    None,
    /// Close as soon as nothing runs; start no new background work.
    WhenFinished,
    /// Running work is being stopped; close as soon as nothing runs.
    Stopping,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkItem {
    pub kind: WorkKind,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkState {
    /// Running work by kind, in a fixed order; empty when idle.
    pub items: Vec<WorkItem>,
    pub closing: CloseMode,
}

/// The register behind [`WorkState`]. Admission and closing share it, so a
/// close can never race an operation that is about to start.
#[derive(Debug, Default)]
pub struct WorkRegister {
    counts: BTreeMap<WorkKind, u32>,
    /// Of `counts`, the operations that are steps inside another piece of
    /// work of the same kind (an SSH check inside a live check): they keep a
    /// close waiting but are not shown as more work.
    parts: BTreeMap<WorkKind, u32>,
    mode: CloseMode,
    closed: bool,
}

impl WorkRegister {
    /// Admits one operation of `kind`, or refuses it with `conflict` once the
    /// app is closing. While a close waits only the owner's own requests are
    /// admitted; while work is being stopped nothing is.
    pub fn begin(&mut self, kind: WorkKind) -> Result<(), AtlasError> {
        let refused = self.closed
            || match self.mode {
                CloseMode::None => false,
                CloseMode::WhenFinished => kind != WorkKind::Request,
                CloseMode::Stopping => true,
            };
        if refused {
            return Err(AtlasError::new(ErrorCode::Conflict));
        }
        *self.counts.entry(kind).or_default() += 1;
        Ok(())
    }

    /// Admits a step inside running work of `kind`, under the same rules.
    pub fn begin_part(&mut self, kind: WorkKind) -> Result<(), AtlasError> {
        self.begin(kind)?;
        *self.parts.entry(kind).or_default() += 1;
        Ok(())
    }

    pub fn end(&mut self, kind: WorkKind) {
        decrement(&mut self.counts, kind);
    }

    pub fn end_part(&mut self, kind: WorkKind) {
        decrement(&mut self.parts, kind);
        decrement(&mut self.counts, kind);
    }

    pub fn running(&self) -> u32 {
        self.counts.values().sum()
    }

    /// The window's close button: closes at once when idle, otherwise leaves
    /// everything running and lets the owner choose.
    pub fn request_close(&mut self) -> bool {
        if self.closed || self.running() == 0 {
            self.closed = true;
            return true;
        }
        false
    }

    /// The owner's choice in the close dialog; `None` cancels a pending close.
    pub fn set_mode(&mut self, mode: CloseMode) {
        if !self.closed {
            self.mode = mode;
        }
    }

    pub fn mode(&self) -> CloseMode {
        self.mode
    }

    /// True once, when a pending close may now go ahead.
    pub fn close_due(&mut self) -> bool {
        if self.closed || self.mode == CloseMode::None || self.running() != 0 {
            return false;
        }
        self.closed = true;
        true
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Whether running work should throw away what it has not saved yet.
    pub fn stopping(&self) -> bool {
        self.mode == CloseMode::Stopping
    }

    pub fn state(&self) -> WorkState {
        WorkState {
            items: self
                .counts
                .iter()
                .map(|(kind, count)| WorkItem {
                    kind: *kind,
                    // At least one: steps can outlive the work that began them.
                    count: count
                        .saturating_sub(self.parts.get(kind).copied().unwrap_or(0))
                        .max(1),
                })
                .collect(),
            closing: self.mode,
        }
    }
}

fn decrement(map: &mut BTreeMap<WorkKind, u32>, kind: WorkKind) {
    if let Some(count) = map.get_mut(&kind) {
        *count = count.saturating_sub(1);
        if *count == 0 {
            map.remove(&kind);
        }
    }
}

pub fn typescript_contracts(config: &Config) -> String {
    [
        WorkKind::decl(config),
        CloseMode::decl(config),
        WorkItem::decl(config),
        WorkState::decl(config),
    ]
    .into_iter()
    .map(|d| format!("export {d}\n"))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_closes_at_once_and_then_admits_nothing() {
        let mut work = WorkRegister::default();
        assert!(work.request_close());
        assert!(work.begin(WorkKind::Request).is_err());
    }

    #[test]
    fn busy_close_leaves_work_running_and_reports_it() {
        let mut work = WorkRegister::default();
        work.begin(WorkKind::LiveCheck).unwrap();
        work.begin(WorkKind::LiveCheck).unwrap();
        work.begin(WorkKind::Request).unwrap();
        assert!(!work.request_close());
        // A refused close changes nothing: background work still starts.
        work.begin(WorkKind::ReachabilityCheck).unwrap();
        let state = work.state();
        assert_eq!(state.closing, CloseMode::None);
        assert_eq!(
            state.items,
            vec![
                WorkItem {
                    kind: WorkKind::Request,
                    count: 1
                },
                WorkItem {
                    kind: WorkKind::ReachabilityCheck,
                    count: 1
                },
                WorkItem {
                    kind: WorkKind::LiveCheck,
                    count: 2
                },
            ]
        );
    }

    #[test]
    fn close_when_finished_admits_only_requests_and_closes_when_idle() {
        let mut work = WorkRegister::default();
        work.begin(WorkKind::LiveCheck).unwrap();
        work.set_mode(CloseMode::WhenFinished);
        assert!(work.begin(WorkKind::ReachabilityCheck).is_err());
        assert!(work.begin(WorkKind::PluginJob).is_err());
        assert!(work.begin(WorkKind::OpenSession).is_err());
        work.begin(WorkKind::Request).unwrap();
        assert!(!work.stopping());
        work.end(WorkKind::LiveCheck);
        assert!(!work.close_due());
        work.end(WorkKind::Request);
        assert!(work.close_due());
        assert!(!work.close_due(), "due only once");
        assert!(work.is_closed());
    }

    #[test]
    fn stopping_admits_nothing_and_asks_work_to_discard() {
        let mut work = WorkRegister::default();
        work.begin(WorkKind::PluginJob).unwrap();
        work.set_mode(CloseMode::Stopping);
        assert!(work.stopping());
        assert!(work.begin(WorkKind::Request).is_err());
        work.end(WorkKind::PluginJob);
        assert!(work.close_due());
    }

    #[test]
    fn steps_inside_work_keep_a_close_waiting_but_are_not_shown_as_more_work() {
        let mut work = WorkRegister::default();
        work.begin(WorkKind::LiveCheck).unwrap();
        work.begin_part(WorkKind::LiveCheck).unwrap();
        work.begin_part(WorkKind::LiveCheck).unwrap();
        assert_eq!(
            work.state().items,
            vec![WorkItem {
                kind: WorkKind::LiveCheck,
                count: 1
            }]
        );
        assert!(!work.request_close());
        work.end(WorkKind::LiveCheck);
        // A step that outlives its check is still shown, as one.
        assert_eq!(
            work.state().items,
            vec![WorkItem {
                kind: WorkKind::LiveCheck,
                count: 1
            }]
        );
        work.end_part(WorkKind::LiveCheck);
        work.end_part(WorkKind::LiveCheck);
        assert!(work.state().items.is_empty());
        assert!(work.request_close());
    }

    #[test]
    fn cancelling_a_pending_close_restores_normal_work() {
        let mut work = WorkRegister::default();
        work.begin(WorkKind::LiveCheck).unwrap();
        work.set_mode(CloseMode::WhenFinished);
        work.set_mode(CloseMode::None);
        work.begin(WorkKind::ReachabilityCheck).unwrap();
        work.end(WorkKind::LiveCheck);
        work.end(WorkKind::ReachabilityCheck);
        assert!(!work.close_due());
        assert!(work.state().items.is_empty());
    }
}
