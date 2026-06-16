//! Plugin configuration structures.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of plugin runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PluginType {
    /// Lua script plugin.
    Lua,
    /// WebAssembly plugin.
    Wasm,
    /// Native dynamic library (future).
    Native,
}

impl std::fmt::Display for PluginType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PluginType::Lua => write!(f, "lua"),
            PluginType::Wasm => write!(f, "wasm"),
            PluginType::Native => write!(f, "native"),
        }
    }
}

/// Per-plugin configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginConfig {
    /// Unique name of the plugin.
    pub name: String,
    /// Human-readable description.
    #[serde(default)]
    pub description: String,
    /// Semantic version.
    #[serde(default = "default_version")]
    pub version: String,
    /// Plugin runtime type.
    pub plugin_type: PluginType,
    /// Entry-point file relative to the plugin directory.
    pub entry: String,
    /// Whether the plugin is enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Plugin-specific settings.
    #[serde(default)]
    pub settings: HashMap<String, serde_json::Value>,
    /// Event subscriptions.
    #[serde(default)]
    pub events: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_version() -> String {
    "0.1.0".into()
}

impl PluginConfig {
    /// Create a new plugin config with required fields.
    pub fn new(name: impl Into<String>, plugin_type: PluginType, entry: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: String::new(),
            version: "0.1.0".into(),
            plugin_type,
            entry: entry.into(),
            enabled: true,
            settings: HashMap::new(),
            events: Vec::new(),
        }
    }

    /// Load configuration from a TOML/JSON string.
    pub fn from_json(s: &str) -> crate::Result<Self> {
        serde_json::from_str(s).map_err(|e| crate::PluginError::InvalidManifest(e.to_string()))
    }

    /// Serialize configuration to JSON.
    pub fn to_json(&self) -> crate::Result<String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| crate::PluginError::InvalidManifest(e.to_string()))
    }

    /// Check if the plugin subscribes to a given event name.
    pub fn subscribes_to(&self, event_name: &str) -> bool {
        self.events.is_empty() || self.events.iter().any(|e| e == event_name)
    }
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            description: String::new(),
            version: "0.1.0".into(),
            plugin_type: PluginType::Lua,
            entry: String::new(),
            enabled: true,
            settings: HashMap::new(),
            events: Vec::new(),
        }
    }
}
