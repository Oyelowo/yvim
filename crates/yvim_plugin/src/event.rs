//! Events that can be dispatched to plugins.

use serde::{Deserialize, Serialize};

/// Events that plugins can react to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PluginEvent {
    /// Editor started.
    EditorStarted,
    /// Editor is shutting down.
    EditorShutdown,
    /// A buffer was opened.
    BufferOpened {
        /// Path to the opened file.
        path: String,
    },
    /// A buffer was saved.
    BufferSaved {
        /// Path to the saved file.
        path: String,
    },
    /// Mode changed (e.g. Normal -> Insert).
    ModeChanged {
        /// Previous mode name.
        from: String,
        /// New mode name.
        to: String,
    },
    /// A key was pressed.
    KeyPressed {
        /// Key representation.
        key: String,
    },
    /// Custom event with arbitrary payload.
    Custom {
        /// Event name.
        name: String,
        /// Event payload.
        payload: String,
    },
}

impl PluginEvent {
    /// Returns the event name as a static string.
    pub fn name(&self) -> &'static str {
        match self {
            PluginEvent::EditorStarted => "editor_started",
            PluginEvent::EditorShutdown => "editor_shutdown",
            PluginEvent::BufferOpened { .. } => "buffer_opened",
            PluginEvent::BufferSaved { .. } => "buffer_saved",
            PluginEvent::ModeChanged { .. } => "mode_changed",
            PluginEvent::KeyPressed { .. } => "key_pressed",
            PluginEvent::Custom { .. } => "custom",
        }
    }
}
