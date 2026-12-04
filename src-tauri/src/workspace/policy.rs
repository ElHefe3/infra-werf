//! The owner's safety policy and plugin safety levels (T072).
//!
//! Only the main window reaches these commands, and only with a PIN set and
//! entered. With no PIN set a change is refused, so the owner is asked to set
//! one first. No plugin path calls anything here.
use super::*;
use atlas_core::policy_store::PolicyState;
use atlas_core::profiles::Profile;
use atlas_core::safety_level::SafetyLevel;

impl Workspace {
    /// The owner is the one at the keyboard: a PIN exists and was entered.
    fn require_owner(&self) -> Result<(), AtlasError> {
        if !self.pin_status()?.set {
            return Err(AtlasError::new(ErrorCode::Denied));
        }
        self.require_pin()
    }

    pub fn policy_state(&self) -> Result<PolicyState, AtlasError> {
        self.with_store(|store| Ok(store.policy_state()))
    }

    pub fn policy_set_profile(&self, profile: &str) -> Result<PolicyState, AtlasError> {
        let profile = Profile::ALL
            .into_iter()
            .find(|p| p.word() == profile)
            .ok_or_else(|| AtlasError::new(ErrorCode::InvalidInput))?;
        self.require_owner()?;
        let state = self.with_store(|store| {
            store.policy_set_profile(profile)?;
            Ok(store.policy_state())
        });
        self.plugins_changed();
        state
    }

    pub fn policy_set_value(&self, setting: &str, value: &str) -> Result<PolicyState, AtlasError> {
        self.require_owner()?;
        let state = self.with_store(|store| {
            store.policy_set_value(setting, value)?;
            Ok(store.policy_state())
        });
        self.plugins_changed();
        state
    }

    /// Sets the workspace's value for a setting (T073), optionally locking
    /// it, and queues the change for sharing (T074). The owner is the actor.
    pub fn workspace_setting_set(
        &self,
        key: &str,
        value: &atlas_core::settings::SettingValue,
        locked: bool,
    ) -> Result<Vec<atlas_core::settings::SettingReading>, AtlasError> {
        self.require_owner()?;
        self.with_store(|store| {
            store.set_workspace_setting(
                atlas_core::settings::BUILT_IN,
                atlas_core::settings::OWNER,
                key,
                value,
                locked,
            )?;
            store.settings()
        })
    }

    /// Removes the workspace's value so the default answers; queued too.
    pub fn workspace_setting_clear(
        &self,
        key: &str,
    ) -> Result<Vec<atlas_core::settings::SettingReading>, AtlasError> {
        self.require_owner()?;
        self.with_store(|store| {
            store.clear_workspace_setting(atlas_core::settings::BUILT_IN, key)?;
            store.settings()
        })
    }

    pub fn plugin_set_level(
        &self,
        plugin: &str,
        level: &str,
    ) -> Result<atlas_core::plugin_host::PluginsState, AtlasError> {
        let level =
            SafetyLevel::parse(level).ok_or_else(|| AtlasError::new(ErrorCode::InvalidInput))?;
        self.require_owner()?;
        let directory = self.plugins_directory();
        let state = self.with_store(|store| {
            store.plugin_set_level_gated(&directory, plugin, level)?;
            store.plugins_state(&directory)
        });
        self.plugins_changed_for(Some(plugin));
        state
    }
}
