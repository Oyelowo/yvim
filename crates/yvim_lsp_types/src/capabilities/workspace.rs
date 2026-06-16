//! Workspace capability types.

use serde::{Deserialize, Serialize};

/// Workspace specific client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apply_edit: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_edit: Option<WorkspaceEditClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub did_change_configuration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub did_change_watched_files: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_folders: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration: Option<bool>,
}

/// Workspace edit client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEditClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_changes: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_client_capabilities_roundtrip() {
        let caps = WorkspaceClientCapabilities {
            apply_edit: Some(false),
            workspace_edit: Some(WorkspaceEditClientCapabilities {
                document_changes: Some(false),
            }),
            did_change_configuration: None,
            did_change_watched_files: None,
            workspace_folders: Some(true),
            configuration: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: WorkspaceClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_workspace_edit_client_capabilities_roundtrip() {
        let caps = WorkspaceEditClientCapabilities {
            document_changes: Some(true),
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: WorkspaceEditClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_workspace_client_capabilities_empty() {
        let caps = WorkspaceClientCapabilities {
            apply_edit: None,
            workspace_edit: None,
            did_change_configuration: None,
            did_change_watched_files: None,
            workspace_folders: None,
            configuration: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        assert_eq!(json, "{}");
        let de: WorkspaceClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_workspace_edit_client_capabilities_empty() {
        let caps = WorkspaceEditClientCapabilities {
            document_changes: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        assert_eq!(json, "{}");
        let de: WorkspaceEditClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }
}
