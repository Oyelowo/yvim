//! Plugin trait and implementations.

use crate::{PluginConfig, PluginError, PluginEvent, Result};

/// Core trait that all plugins must implement.
///
/// The plugin manager holds plugins as `Box<dyn Plugin>` so that different
/// runtime backends (Lua, WASM, native) can coexist.
pub trait Plugin: Send + Sync {
    /// Initialize the plugin.
    ///
    /// Called once when the plugin is first loaded. The plugin should set up
    /// any state it needs and register commands / keymaps with the editor.
    fn init(&mut self) -> Result<()>;

    /// Shut down the plugin.
    ///
    /// Called when the editor is shutting down or the plugin is being
    /// unloaded. The plugin should persist any state and clean up resources.
    fn shutdown(&mut self) -> Result<()>;

    /// Handle an editor event.
    ///
    /// Only events the plugin has subscribed to (via [`PluginConfig::events`])
    /// are dispatched. An empty `events` list means the plugin receives all
    /// events.
    fn on_event(&mut self, event: &PluginEvent) -> Result<()>;

    /// Return the plugin's configuration.
    fn config(&self) -> &PluginConfig;

    /// Return a mutable reference to the plugin's configuration.
    fn config_mut(&mut self) -> &mut PluginConfig;

    /// Check if the plugin is currently active.
    fn is_active(&self) -> bool {
        self.config().enabled
    }

    /// Return a reference to `dyn Any` for downcasting.
    fn as_any(&self) -> &dyn std::any::Any;

    /// Return a mutable reference to `dyn Any` for downcasting.
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

/// A stub plugin used when the real runtime is not available.
///
/// This is useful for testing and for defining the infrastructure before
/// Lua/WASM runtimes are integrated.
pub struct StubPlugin {
    config: PluginConfig,
    active: bool,
    events_received: Vec<PluginEvent>,
}

impl StubPlugin {
    /// Create a new stub plugin from a config.
    pub fn new(config: PluginConfig) -> Self {
        Self {
            config,
            active: false,
            events_received: Vec::new(),
        }
    }

    /// Return the list of events this plugin has received.
    pub fn events_received(&self) -> &[PluginEvent] {
        &self.events_received
    }

    /// Clear the event history.
    pub fn clear_events(&mut self) {
        self.events_received.clear();
    }
}

impl Plugin for StubPlugin {
    fn init(&mut self) -> Result<()> {
        if self.config.entry.is_empty() {
            return Err(PluginError::InvalidManifest("missing entry point".into()));
        }
        self.active = true;
        Ok(())
    }

    fn shutdown(&mut self) -> Result<()> {
        self.active = false;
        Ok(())
    }

    fn on_event(&mut self, event: &PluginEvent) -> Result<()> {
        if !self.is_active() {
            return Err(PluginError::Runtime("plugin is not active".into()));
        }
        if !self.config.subscribes_to(event.name()) {
            return Ok(());
        }
        self.events_received.push(event.clone());
        Ok(())
    }

    fn config(&self) -> &PluginConfig {
        &self.config
    }

    fn config_mut(&mut self) -> &mut PluginConfig {
        &mut self.config
    }

    fn is_active(&self) -> bool {
        self.active && self.config.enabled
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Load a plugin configuration from a plugin directory.
///
/// Looks for `plugin.json` or `plugin.toml` in the directory and parses it
/// into a [`PluginConfig`].
pub fn load_plugin_config(dir: &std::path::Path) -> Result<PluginConfig> {
    let json_path = dir.join("plugin.json");
    if json_path.exists() {
        let contents =
            std::fs::read_to_string(&json_path).map_err(|e| PluginError::Io(e.to_string()))?;
        return PluginConfig::from_json(&contents);
    }

    let toml_path = dir.join("plugin.toml");
    if toml_path.exists() {
        let contents =
            std::fs::read_to_string(&toml_path).map_err(|e| PluginError::Io(e.to_string()))?;
        return toml::from_str(&contents).map_err(|e| PluginError::InvalidManifest(e.to_string()));
    }

    Err(PluginError::InvalidManifest(format!(
        "no plugin.json or plugin.toml found in {}",
        dir.display()
    )))
}
