//! Window capability types.

use serde::{Deserialize, Serialize};

/// Window specific client capabilities.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WindowClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_done_progress: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_client_capabilities_roundtrip() {
        let caps = WindowClientCapabilities {
            work_done_progress: Some(true),
        };
        let json = serde_json::to_string(&caps).unwrap();
        assert!(json.contains("workDoneProgress"));
        let de: WindowClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_window_client_capabilities_default_empty() {
        let caps = WindowClientCapabilities::default();
        let json = serde_json::to_string(&caps).unwrap();
        assert_eq!(json, "{}");
    }
}
