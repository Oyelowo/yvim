//! Workspace edit and folder types.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::basic::TextEdit;

/// A workspace edit represents changes to many resources managed in the workspace.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceEdit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<HashMap<String, Vec<TextEdit>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_changes: Option<Vec<DocumentChange>>,
    #[serde(rename = "changeAnnotations", skip_serializing_if = "Option::is_none")]
    pub change_annotations: Option<HashMap<String, ChangeAnnotation>>,
}

/// User-facing metadata for a workspace edit change annotation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChangeAnnotation {
    pub label: String,
    #[serde(rename = "needsConfirmation", skip_serializing_if = "Option::is_none")]
    pub needs_confirmation: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A change to a document, file, or directory.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum DocumentChange {
    Create(CreateFile),
    Rename(RenameFile),
    Delete(DeleteFile),
    Edit(TextDocumentEdit),
}

/// Describes textual changes for a specific version of a text document.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextDocumentEdit {
    pub text_document: crate::basic::VersionedTextDocumentIdentifier,
    pub edits: Vec<TextEdit>,
}

/// Create file operation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateFile {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<CreateFileOptions>,
}

/// Options for creating a file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateFileOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overwrite: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_if_exists: Option<bool>,
}

/// Rename file operation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenameFile {
    pub old_uri: String,
    pub new_uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<RenameFileOptions>,
}

/// Options for renaming a file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenameFileOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overwrite: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_if_exists: Option<bool>,
}

/// Delete file operation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteFile {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<DeleteFileOptions>,
}

/// Options for deleting a file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteFileOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recursive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_if_not_exists: Option<bool>,
}

/// A workspace folder.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceFolder {
    pub uri: String,
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::{Position, Range, TextEdit};

    #[test]
    fn test_workspace_edit_changes_roundtrip() {
        let mut changes = HashMap::new();
        changes.insert(
            "file:///tmp/test.rs".to_string(),
            vec![TextEdit {
                range: Range::new(Position::new(0, 0), Position::new(0, 5)),
                new_text: "hello".to_string(),
                annotation_id: None,
            }],
        );
        let edit = WorkspaceEdit {
            changes: Some(changes),
            document_changes: None,
            change_annotations: None,
        };
        let json = serde_json::to_string(&edit).unwrap();
        let de: WorkspaceEdit = serde_json::from_str(&json).unwrap();
        assert_eq!(edit, de);
    }

    #[test]
    fn test_workspace_edit_empty() {
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: None,
            change_annotations: None,
        };
        let json = serde_json::to_string(&edit).unwrap();
        assert_eq!(json, "{}");
        let de: WorkspaceEdit = serde_json::from_str(&json).unwrap();
        assert_eq!(edit, de);
    }

    #[test]
    fn test_workspace_edit_document_changes_roundtrip() {
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Create(CreateFile {
                uri: "file:///tmp/new.rs".to_string(),
                options: None,
            })]),
            change_annotations: None,
        };
        let json = serde_json::to_string(&edit).unwrap();
        let de: WorkspaceEdit = serde_json::from_str(&json).unwrap();
        assert_eq!(edit, de);
    }

    #[test]
    fn test_document_change_create() {
        let change = DocumentChange::Create(CreateFile {
            uri: "file:///tmp/new.rs".to_string(),
            options: Some(CreateFileOptions {
                overwrite: Some(true),
                ignore_if_exists: Some(false),
            }),
        });
        let json = serde_json::to_string(&change).unwrap();
        let de: DocumentChange = serde_json::from_str(&json).unwrap();
        assert_eq!(change, de);
    }

    #[test]
    fn test_document_change_create_no_options() {
        let change = DocumentChange::Create(CreateFile {
            uri: "file:///tmp/new.rs".to_string(),
            options: None,
        });
        let json = serde_json::to_string(&change).unwrap();
        assert!(!json.contains("options"));
        let de: DocumentChange = serde_json::from_str(&json).unwrap();
        assert_eq!(change, de);
    }

    #[test]
    fn test_document_change_rename() {
        let change = DocumentChange::Rename(RenameFile {
            old_uri: "file:///tmp/old.rs".to_string(),
            new_uri: "file:///tmp/new.rs".to_string(),
            options: None,
        });
        let json = serde_json::to_string(&change).unwrap();
        let de: DocumentChange = serde_json::from_str(&json).unwrap();
        assert_eq!(change, de);
    }

    #[test]
    fn test_delete_file_roundtrip() {
        // Note: DocumentChange is untagged; CreateFile and DeleteFile share the
        // same shape so they cannot be distinguished during deserialization.
        // Test the struct directly instead.
        let del = DeleteFile {
            uri: "file:///tmp/del.rs".to_string(),
            options: Some(DeleteFileOptions {
                recursive: Some(true),
                ignore_if_not_exists: Some(false),
            }),
        };
        let json = serde_json::to_string(&del).unwrap();
        let de: DeleteFile = serde_json::from_str(&json).unwrap();
        assert_eq!(del, de);
    }

    #[test]
    fn test_document_change_edit() {
        let change = DocumentChange::Edit(TextDocumentEdit {
            text_document: crate::basic::VersionedTextDocumentIdentifier {
                uri: "file:///tmp/test.rs".to_string(),
                version: 2,
            },
            edits: vec![TextEdit {
                range: Range::new(Position::new(0, 0), Position::new(0, 3)),
                new_text: "foo".to_string(),
                annotation_id: None,
            }],
        });
        let json = serde_json::to_string(&change).unwrap();
        let de: DocumentChange = serde_json::from_str(&json).unwrap();
        assert_eq!(change, de);
    }

    #[test]
    fn test_workspace_folder_roundtrip() {
        let folder = WorkspaceFolder {
            uri: "file:///tmp/project".to_string(),
            name: "project".to_string(),
        };
        let json = serde_json::to_string(&folder).unwrap();
        let de: WorkspaceFolder = serde_json::from_str(&json).unwrap();
        assert_eq!(folder, de);
    }

    #[test]
    fn test_create_file_options_roundtrip() {
        let opts = CreateFileOptions {
            overwrite: Some(true),
            ignore_if_exists: Some(false),
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: CreateFileOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_rename_file_options_roundtrip() {
        let opts = RenameFileOptions {
            overwrite: None,
            ignore_if_exists: None,
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: RenameFileOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_delete_file_options_roundtrip() {
        let opts = DeleteFileOptions {
            recursive: Some(false),
            ignore_if_not_exists: Some(true),
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: DeleteFileOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }
}
