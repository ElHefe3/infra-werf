//! Shared domain contracts. Native commands and coordinator transports use the
//! same definitions; neither this crate nor a DTO grants authenticated access.
pub mod catalog;
pub mod contracts;
pub mod extensions;
pub mod files;
pub mod health;
pub mod inventory;
pub mod monitoring;
pub mod operations;
pub mod pack;
pub mod pin;
pub mod plugin;
pub mod plugin_host;
pub mod plugin_install;
pub mod plugin_jobs;
pub mod plugin_sandbox;
pub mod plugin_view;
pub mod policy;
pub mod policy_store;
pub mod profiles;
pub mod safety_level;
pub mod settings;
mod sftp;
pub mod ssh;
pub mod store;
pub mod sync;
pub mod terminal;
pub mod tunnel;
pub mod validation;
pub mod work;
pub mod workloads;

pub use contracts::*;
pub use store::{MigrationSummary, Store, migrate_legacy, restore_legacy};
pub use validation::{coordinate, hostname, observation_time, text};
