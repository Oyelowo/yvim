//! Plugin manager: loading, lifecycle, and event dispatch.

use crate::{Plugin, PluginError, PluginEvent, Result, StubPlugin, load_plugin_config};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tracing::{debug, error, info, warn};

/// Default plugin directory relative to the user's home.
pub const DEFAULT_PLUGIN_DIR: &str = ".config/yvim/plugins";

/// Manages the lifecycle of all plugins.
pub struct PluginManager {
    plugins: HashMap<String, Box<dyn Plugin>>,
    plugin_dir: PathBuf,
}

impl PluginManager {
    /// Create a new manager with the default plugin directory (`~/.config/yvim/plugins`).
    pub fn new() -> Self {
        let plugin_dir = dirs::home_dir()
            .map(|h| h.join(DEFAULT_PLUGIN_DIR))
            .unwrap_or_else(|| PathBuf::from(DEFAULT_PLUGIN_DIR));
        Self {
            plugins: HashMap::new(),
            plugin_dir,
        }
    }

    /// Create a new manager with a custom plugin directory.
    pub fn with_dir(plugin_dir: impl Into<PathBuf>) -> Self {
        Self {
            plugins: HashMap::new(),
            plugin_dir: plugin_dir.into(),
        }
    }

    /// Load all plugins from the plugin directory.
    ///
    /// Each subdirectory is treated as a plugin. The manager looks for
    /// `plugin.json` or `plugin.toml` inside each subdirectory.
    pub fn load_all(&mut self) -> Result<()> {
        if !self.plugin_dir.exists() {
            return Err(PluginError::Directory(format!(
                "plugin directory does not exist: {}",
                self.plugin_dir.display()
            )));
        }

        for entry in walkdir::WalkDir::new(&self.plugin_dir)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path == self.plugin_dir {
                continue;
            }
            if path.is_dir() {
                match self.load_from_dir(path) {
                    Ok(name) => info!("loaded plugin: {}", name),
                    Err(e) => warn!("failed to load plugin from {}: {}", path.display(), e),
                }
            }
        }

        Ok(())
    }

    /// Load a single plugin from a directory.
    fn load_from_dir(&mut self, dir: &Path) -> Result<String> {
        let config = load_plugin_config(dir)?;
        let name = config.name.clone();

        if self.plugins.contains_key(&name) {
            return Err(PluginError::InvalidManifest(format!(
                "plugin '{}' already loaded",
                name
            )));
        }

        let mut plugin = Box::new(StubPlugin::new(config));
        plugin.init()?;
        self.plugins.insert(name.clone(), plugin);
        Ok(name)
    }

    /// Register a plugin directly (useful for testing and built-in plugins).
    pub fn register(&mut self, mut plugin: Box<dyn Plugin>) -> Result<()> {
        let name = plugin.config().name.clone();
        if self.plugins.contains_key(&name) {
            return Err(PluginError::InvalidManifest(format!(
                "plugin '{}' already registered",
                name
            )));
        }
        plugin.init()?;
        self.plugins.insert(name, plugin);
        Ok(())
    }

    /// Unload a plugin by name.
    pub fn unload(&mut self, name: &str) -> Result<()> {
        let mut plugin = self
            .plugins
            .remove(name)
            .ok_or_else(|| PluginError::NotFound(name.to_string()))?;
        plugin.shutdown()?;
        Ok(())
    }

    /// Shut down all plugins and clear the registry.
    pub fn shutdown_all(&mut self) {
        for (name, plugin) in self.plugins.iter_mut() {
            if let Err(e) = plugin.shutdown() {
                error!("failed to shutdown plugin '{}': {}", name, e);
            }
        }
        self.plugins.clear();
    }

    /// Dispatch an event to all active plugins that subscribe to it.
    pub fn dispatch_event(&mut self, event: &PluginEvent) {
        for (name, plugin) in self.plugins.iter_mut() {
            if !plugin.is_active() {
                continue;
            }
            if let Err(e) = plugin.on_event(event) {
                error!("plugin '{}' event handler error: {}", name, e);
            }
        }
    }

    /// Get a reference to a plugin by name.
    pub fn get(&self, name: &str) -> Option<&dyn Plugin> {
        self.plugins.get(name).map(|p| p.as_ref())
    }

    /// Get a mutable reference to a plugin by name.
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Box<dyn Plugin>> {
        self.plugins.get_mut(name)
    }

    /// Return the names of all loaded plugins.
    pub fn plugin_names(&self) -> Vec<&str> {
        self.plugins.keys().map(|s| s.as_str()).collect()
    }

    /// Return the number of loaded plugins.
    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    /// Check if no plugins are loaded.
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    /// Return the plugin directory path.
    pub fn plugin_dir(&self) -> &Path {
        &self.plugin_dir
    }

    /// Enable or disable a plugin by name.
    pub fn set_enabled(&mut self, name: &str, enabled: bool) -> Result<()> {
        let plugin = self
            .plugins
            .get_mut(name)
            .ok_or_else(|| PluginError::NotFound(name.to_string()))?;
        plugin.config_mut().enabled = enabled;
        debug!("plugin '{}' enabled={}", name, enabled);
        Ok(())
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}
