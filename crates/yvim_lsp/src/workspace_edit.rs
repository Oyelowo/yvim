//! Applying `WorkspaceEdit` values to local buffers or files.

use std::collections::HashMap;

use thiserror::Error;
use yvim_lsp_types::{
    CreateFile, DeleteFile, DocumentChange, RenameFile, TextDocumentEdit, TextEdit, WorkspaceEdit,
};

/// Errors that can occur while applying a workspace edit.
#[derive(Debug, Error)]
pub enum WorkspaceEditError {
    #[error("buffer not found for URI: {0}")]
    MissingBuffer(String),
    #[error("change annotation {id} ({label}) requires confirmation")]
    NeedsConfirmation { id: String, label: String },
    #[error("cannot create file that already exists: {0}")]
    AlreadyExists(String),
    #[error("cannot rename; source missing: {0}")]
    RenameSourceMissing(String),
    #[error("cannot rename; target already exists: {0}")]
    RenameTargetExists(String),
    #[error("cannot delete; file missing: {0}")]
    DeleteMissing(String),
}

/// Abstraction over the buffers/files a workspace edit operates on.
pub trait Buffers {
    /// Read the current contents of `uri`.
    fn read(&self, uri: &str) -> Option<String>;

    /// Write `content` to `uri`.
    fn write(&mut self, uri: &str, content: String) -> Result<(), WorkspaceEditError>;

    /// Create `uri` with the given initial content (or empty).
    fn create(&mut self, uri: &str, content: Option<String>) -> Result<(), WorkspaceEditError>;

    /// Rename `old_uri` to `new_uri`.
    fn rename(&mut self, old_uri: &str, new_uri: &str) -> Result<(), WorkspaceEditError>;

    /// Delete `uri`.
    fn delete(&mut self, uri: &str) -> Result<(), WorkspaceEditError>;
}

/// In-memory buffer provider for tests and non-file-backed editing.
#[derive(Debug, Default, Clone)]
pub struct InMemoryBuffers {
    pub buffers: HashMap<String, String>,
}

impl InMemoryBuffers {
    pub fn new() -> Self {
        Self::default()
    }

    /// Seed a buffer so the applier can read it.
    pub fn insert(&mut self, uri: impl Into<String>, content: impl Into<String>) {
        self.buffers.insert(uri.into(), content.into());
    }
}

impl Buffers for InMemoryBuffers {
    fn read(&self, uri: &str) -> Option<String> {
        self.buffers.get(uri).cloned()
    }

    fn write(&mut self, uri: &str, content: String) -> Result<(), WorkspaceEditError> {
        self.buffers.insert(uri.to_string(), content);
        Ok(())
    }

    fn create(&mut self, uri: &str, content: Option<String>) -> Result<(), WorkspaceEditError> {
        if self.buffers.contains_key(uri) {
            return Err(WorkspaceEditError::AlreadyExists(uri.to_string()));
        }
        self.buffers
            .insert(uri.to_string(), content.unwrap_or_default());
        Ok(())
    }

    fn rename(&mut self, old_uri: &str, new_uri: &str) -> Result<(), WorkspaceEditError> {
        let content = self
            .buffers
            .remove(old_uri)
            .ok_or_else(|| WorkspaceEditError::RenameSourceMissing(old_uri.to_string()))?;
        self.buffers.insert(new_uri.to_string(), content);
        Ok(())
    }

    fn delete(&mut self, uri: &str) -> Result<(), WorkspaceEditError> {
        if self.buffers.remove(uri).is_none() {
            return Err(WorkspaceEditError::DeleteMissing(uri.to_string()));
        }
        Ok(())
    }
}

/// Applies a `WorkspaceEdit` to a [`Buffers`] implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct WorkspaceEditApplier;

impl WorkspaceEditApplier {
    pub fn new() -> Self {
        Self
    }

    /// Apply `edit` to `buffers`.
    ///
    /// If the edit contains change annotations that require confirmation, an
    /// error is returned and nothing is applied.
    pub fn apply(
        &self,
        edit: &WorkspaceEdit,
        buffers: &mut impl Buffers,
    ) -> Result<(), WorkspaceEditError> {
        Self::check_annotations(edit)?;

        // LSP says documentChanges takes precedence over changes when present.
        if let Some(ref document_changes) = edit.document_changes {
            for change in document_changes {
                self.apply_document_change(change, buffers)?;
            }
            return Ok(());
        }

        if let Some(ref changes) = edit.changes {
            for (uri, edits) in changes {
                self.apply_text_edits_to_uri(uri, edits, buffers)?;
            }
        }

        Ok(())
    }

    fn check_annotations(edit: &WorkspaceEdit) -> Result<(), WorkspaceEditError> {
        if let Some(ref annotations) = edit.change_annotations {
            for (id, annotation) in annotations {
                if annotation.needs_confirmation == Some(true) {
                    return Err(WorkspaceEditError::NeedsConfirmation {
                        id: id.clone(),
                        label: annotation.label.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    fn apply_text_edits_to_uri(
        &self,
        uri: &str,
        edits: &[TextEdit],
        buffers: &mut impl Buffers,
    ) -> Result<(), WorkspaceEditError> {
        let mut content = buffers
            .read(uri)
            .ok_or_else(|| WorkspaceEditError::MissingBuffer(uri.to_string()))?;
        apply_text_edits(&mut content, edits);
        buffers.write(uri, content)
    }

    fn apply_document_change(
        &self,
        change: &DocumentChange,
        buffers: &mut impl Buffers,
    ) -> Result<(), WorkspaceEditError> {
        match change {
            DocumentChange::Edit(TextDocumentEdit {
                text_document,
                edits,
            }) => self.apply_text_edits_to_uri(&text_document.uri, edits, buffers),
            DocumentChange::Create(create) => self.apply_create(create, buffers),
            DocumentChange::Rename(rename) => self.apply_rename(rename, buffers),
            DocumentChange::Delete(delete) => self.apply_delete(delete, buffers),
        }
    }

    fn apply_create(
        &self,
        create: &CreateFile,
        buffers: &mut impl Buffers,
    ) -> Result<(), WorkspaceEditError> {
        let exists = buffers.read(&create.uri).is_some();
        if let Some(ref options) = create.options {
            if exists && options.ignore_if_exists == Some(true) {
                return Ok(());
            }
            if exists && options.overwrite == Some(true) {
                return buffers.write(&create.uri, String::new());
            }
            if exists {
                return Err(WorkspaceEditError::AlreadyExists(create.uri.clone()));
            }
        } else if exists {
            return Err(WorkspaceEditError::AlreadyExists(create.uri.clone()));
        }
        buffers.create(&create.uri, None)
    }

    fn apply_rename(
        &self,
        rename: &RenameFile,
        buffers: &mut impl Buffers,
    ) -> Result<(), WorkspaceEditError> {
        let target_exists = buffers.read(&rename.new_uri).is_some();
        if let Some(ref options) = rename.options {
            if target_exists && options.ignore_if_exists == Some(true) {
                return Ok(());
            }
            if target_exists && options.overwrite != Some(true) {
                return Err(WorkspaceEditError::RenameTargetExists(
                    rename.new_uri.clone(),
                ));
            }
        } else if target_exists {
            return Err(WorkspaceEditError::RenameTargetExists(
                rename.new_uri.clone(),
            ));
        }

        let content = buffers
            .read(&rename.old_uri)
            .ok_or_else(|| WorkspaceEditError::RenameSourceMissing(rename.old_uri.clone()))?;
        if target_exists {
            buffers.write(&rename.new_uri, content)?;
        } else {
            buffers.create(&rename.new_uri, Some(content))?;
        }
        buffers.delete(&rename.old_uri)
    }

    fn apply_delete(
        &self,
        delete: &DeleteFile,
        buffers: &mut impl Buffers,
    ) -> Result<(), WorkspaceEditError> {
        let exists = buffers.read(&delete.uri).is_some();
        if !exists {
            if let Some(ref options) = delete.options
                && options.ignore_if_not_exists == Some(true)
            {
                return Ok(());
            }
            return Err(WorkspaceEditError::DeleteMissing(delete.uri.clone()));
        }
        buffers.delete(&delete.uri)
    }
}

/// Apply a set of `TextEdit`s to a buffer in-place.
///
/// Edits are applied in descending start-position order so that earlier edits
/// do not invalidate the positions of later edits.
///
/// **Note:** This implementation treats `character` as a byte offset within a
/// line. This matches ASCII content and matches the test fixtures; full UTF-16
/// code-unit support would require converting positions through the buffer's
/// encoding.
pub fn apply_text_edits(content: &mut String, edits: &[TextEdit]) {
    let mut edits: Vec<&TextEdit> = edits.iter().collect();
    edits.sort_by(|a, b| {
        b.range
            .start
            .line
            .cmp(&a.range.start.line)
            .then_with(|| b.range.start.character.cmp(&a.range.start.character))
    });

    for edit in edits {
        let start = byte_offset(content, edit.range.start);
        let end = byte_offset(content, edit.range.end);
        let start = start.min(content.len());
        let end = end.min(content.len());
        content.replace_range(start..end, &edit.new_text);
    }
}

fn byte_offset(text: &str, pos: yvim_lsp_types::Position) -> usize {
    let mut offset = 0;
    for (line_idx, line) in text.split('\n').enumerate() {
        if line_idx == pos.line as usize {
            return offset + line.bytes().take(pos.character as usize).count();
        }
        offset += line.len() + 1; // +1 for the '\n' separator
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_lsp_types::{
        ChangeAnnotation, CreateFileOptions, DeleteFileOptions, Position, Range, RenameFileOptions,
        WorkspaceEdit,
    };

    fn edit(range: Range, new_text: &str) -> TextEdit {
        TextEdit {
            range,
            new_text: new_text.to_string(),
            annotation_id: None,
        }
    }

    #[test]
    fn test_apply_single_text_edit() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "hello world\nsecond line");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: Some(HashMap::from([(
                "file:///a.rs".to_string(),
                vec![edit(
                    Range::new(Position::new(0, 6), Position::new(0, 11)),
                    "Rust",
                )],
            )])),
            document_changes: None,
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert_eq!(
            buffers.read("file:///a.rs").unwrap(),
            "hello Rust\nsecond line"
        );
    }

    #[test]
    fn test_apply_multiple_edits_same_uri() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "one two three");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: Some(HashMap::from([(
                "file:///a.rs".to_string(),
                vec![
                    edit(Range::new(Position::new(0, 8), Position::new(0, 13)), "3"),
                    edit(Range::new(Position::new(0, 4), Position::new(0, 7)), "2"),
                    edit(Range::new(Position::new(0, 0), Position::new(0, 3)), "1"),
                ],
            )])),
            document_changes: None,
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert_eq!(buffers.read("file:///a.rs").unwrap(), "1 2 3");
    }

    #[test]
    fn test_apply_document_changes_in_order() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///old.rs", "content");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![
                DocumentChange::Create(CreateFile {
                    uri: "file:///new.rs".to_string(),
                    options: None,
                }),
                DocumentChange::Rename(RenameFile {
                    old_uri: "file:///old.rs".to_string(),
                    new_uri: "file:///renamed.rs".to_string(),
                    options: None,
                }),
                DocumentChange::Delete(DeleteFile {
                    uri: "file:///new.rs".to_string(),
                    options: Some(DeleteFileOptions {
                        recursive: None,
                        ignore_if_not_exists: None,
                    }),
                }),
            ]),
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert!(buffers.read("file:///old.rs").is_none());
        assert!(buffers.read("file:///new.rs").is_none());
        assert_eq!(buffers.read("file:///renamed.rs").unwrap(), "content");
    }

    #[test]
    fn test_create_respects_ignore_if_exists() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "original");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Create(CreateFile {
                uri: "file:///a.rs".to_string(),
                options: Some(CreateFileOptions {
                    overwrite: None,
                    ignore_if_exists: Some(true),
                }),
            })]),
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert_eq!(buffers.read("file:///a.rs").unwrap(), "original");
    }

    #[test]
    fn test_delete_respects_ignore_if_not_exists() {
        let mut buffers = InMemoryBuffers::new();
        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Delete(DeleteFile {
                uri: "file:///missing.rs".to_string(),
                options: Some(DeleteFileOptions {
                    recursive: None,
                    ignore_if_not_exists: Some(true),
                }),
            })]),
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert!(buffers.read("file:///missing.rs").is_none());
    }

    #[test]
    fn test_rename_respects_overwrite() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///old.rs", "old content");
        buffers.insert("file:///new.rs", "new content");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Rename(RenameFile {
                old_uri: "file:///old.rs".to_string(),
                new_uri: "file:///new.rs".to_string(),
                options: Some(RenameFileOptions {
                    overwrite: Some(true),
                    ignore_if_exists: None,
                }),
            })]),
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert!(buffers.read("file:///old.rs").is_none());
        assert_eq!(buffers.read("file:///new.rs").unwrap(), "old content");
    }

    #[test]
    fn test_change_annotation_needs_confirmation() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "x");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: Some(HashMap::from([(
                "file:///a.rs".to_string(),
                vec![edit(
                    Range::new(Position::new(0, 0), Position::new(0, 1)),
                    "y",
                )],
            )])),
            document_changes: None,
            change_annotations: Some(HashMap::from([(
                "ann1".to_string(),
                ChangeAnnotation {
                    label: "Rename symbol".to_string(),
                    needs_confirmation: Some(true),
                    description: None,
                },
            )])),
        };

        let err = applier.apply(&edit, &mut buffers).unwrap_err();
        assert!(err.to_string().contains("Rename symbol"));
        // No edits should have been applied.
        assert_eq!(buffers.read("file:///a.rs").unwrap(), "x");
    }

    #[test]
    fn test_apply_empty_workspace_edit() {
        let mut buffers = InMemoryBuffers::new();
        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: None,
            change_annotations: None,
        };
        applier.apply(&edit, &mut buffers).unwrap();
        assert!(buffers.buffers.is_empty());
    }

    #[test]
    fn test_document_changes_take_precedence_over_changes() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "alpha");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: Some(HashMap::from([(
                "file:///a.rs".to_string(),
                vec![edit(
                    Range::new(Position::new(0, 0), Position::new(0, 5)),
                    "beta",
                )],
            )])),
            document_changes: Some(vec![DocumentChange::Delete(DeleteFile {
                uri: "file:///a.rs".to_string(),
                options: None,
            })]),
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert!(buffers.read("file:///a.rs").is_none());
    }

    #[test]
    fn test_apply_text_edit_insertion() {
        let mut content = "hello world".to_string();
        apply_text_edits(
            &mut content,
            &[edit(
                Range::new(Position::new(0, 5), Position::new(0, 5)),
                ",",
            )],
        );
        assert_eq!(content, "hello, world");
    }

    #[test]
    fn test_apply_text_edit_deletion() {
        let mut content = "hello world".to_string();
        apply_text_edits(
            &mut content,
            &[edit(
                Range::new(Position::new(0, 5), Position::new(0, 11)),
                "",
            )],
        );
        assert_eq!(content, "hello");
    }

    #[test]
    fn test_apply_text_edit_multiline() {
        let mut content = "line1\nline2\nline3".to_string();
        apply_text_edits(
            &mut content,
            &[edit(
                Range::new(Position::new(0, 0), Position::new(2, 5)),
                "replaced",
            )],
        );
        assert_eq!(content, "replaced");
    }

    #[test]
    fn test_apply_text_edit_out_of_bounds_clamped() {
        let mut content = "short".to_string();
        apply_text_edits(
            &mut content,
            &[edit(
                Range::new(Position::new(0, 100), Position::new(1, 100)),
                "x",
            )],
        );
        assert_eq!(content, "shortx");
    }

    #[test]
    fn test_apply_text_edit_empty_edits_noop() {
        let mut content = "unchanged".to_string();
        apply_text_edits(&mut content, &[]);
        assert_eq!(content, "unchanged");
    }

    #[test]
    fn test_create_without_options_fails_if_exists() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "x");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Create(CreateFile {
                uri: "file:///a.rs".to_string(),
                options: None,
            })]),
            change_annotations: None,
        };

        let err = applier.apply(&edit, &mut buffers).unwrap_err();
        assert!(matches!(err, WorkspaceEditError::AlreadyExists(_)));
    }

    #[test]
    fn test_create_with_overwrite() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "old");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Create(CreateFile {
                uri: "file:///a.rs".to_string(),
                options: Some(CreateFileOptions {
                    overwrite: Some(true),
                    ignore_if_exists: None,
                }),
            })]),
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert_eq!(buffers.read("file:///a.rs").unwrap(), "");
    }

    #[test]
    fn test_delete_without_options_missing_fails() {
        let mut buffers = InMemoryBuffers::new();
        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Delete(DeleteFile {
                uri: "file:///missing.rs".to_string(),
                options: None,
            })]),
            change_annotations: None,
        };

        let err = applier.apply(&edit, &mut buffers).unwrap_err();
        assert!(matches!(err, WorkspaceEditError::DeleteMissing(_)));
    }

    #[test]
    fn test_rename_without_overwrite_target_exists_fails() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///old.rs", "old");
        buffers.insert("file:///new.rs", "new");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Rename(RenameFile {
                old_uri: "file:///old.rs".to_string(),
                new_uri: "file:///new.rs".to_string(),
                options: None,
            })]),
            change_annotations: None,
        };

        let err = applier.apply(&edit, &mut buffers).unwrap_err();
        assert!(matches!(err, WorkspaceEditError::RenameTargetExists(_)));
    }

    #[test]
    fn test_rename_source_missing_fails() {
        let mut buffers = InMemoryBuffers::new();
        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Rename(RenameFile {
                old_uri: "file:///old.rs".to_string(),
                new_uri: "file:///new.rs".to_string(),
                options: None,
            })]),
            change_annotations: None,
        };

        let err = applier.apply(&edit, &mut buffers).unwrap_err();
        assert!(matches!(err, WorkspaceEditError::RenameSourceMissing(_)));
    }

    #[test]
    fn test_multiple_uris_in_changes() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "aaa");
        buffers.insert("file:///b.rs", "bbb");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: Some(HashMap::from([
                (
                    "file:///a.rs".to_string(),
                    vec![edit(
                        Range::new(Position::new(0, 0), Position::new(0, 3)),
                        "a2",
                    )],
                ),
                (
                    "file:///b.rs".to_string(),
                    vec![edit(
                        Range::new(Position::new(0, 0), Position::new(0, 3)),
                        "b2",
                    )],
                ),
            ])),
            document_changes: None,
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert_eq!(buffers.read("file:///a.rs").unwrap(), "a2");
        assert_eq!(buffers.read("file:///b.rs").unwrap(), "b2");
    }

    #[test]
    fn test_missing_buffer_for_text_edits() {
        let mut buffers = InMemoryBuffers::new();
        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: Some(HashMap::from([(
                "file:///missing.rs".to_string(),
                vec![edit(
                    Range::new(Position::new(0, 0), Position::new(0, 1)),
                    "x",
                )],
            )])),
            document_changes: None,
            change_annotations: None,
        };

        let err = applier.apply(&edit, &mut buffers).unwrap_err();
        assert!(matches!(err, WorkspaceEditError::MissingBuffer(_)));
    }

    #[test]
    fn test_rename_ignore_if_exists() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///old.rs", "old");
        buffers.insert("file:///new.rs", "new");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: None,
            document_changes: Some(vec![DocumentChange::Rename(RenameFile {
                old_uri: "file:///old.rs".to_string(),
                new_uri: "file:///new.rs".to_string(),
                options: Some(RenameFileOptions {
                    overwrite: None,
                    ignore_if_exists: Some(true),
                }),
            })]),
            change_annotations: None,
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert_eq!(buffers.read("file:///old.rs").unwrap(), "old");
        assert_eq!(buffers.read("file:///new.rs").unwrap(), "new");
    }

    #[test]
    fn test_change_annotation_false_does_not_block() {
        let mut buffers = InMemoryBuffers::new();
        buffers.insert("file:///a.rs", "x");

        let applier = WorkspaceEditApplier::new();
        let edit = WorkspaceEdit {
            changes: Some(HashMap::from([(
                "file:///a.rs".to_string(),
                vec![edit(
                    Range::new(Position::new(0, 0), Position::new(0, 1)),
                    "y",
                )],
            )])),
            document_changes: None,
            change_annotations: Some(HashMap::from([(
                "ann1".to_string(),
                ChangeAnnotation {
                    label: "L".to_string(),
                    needs_confirmation: Some(false),
                    description: None,
                },
            )])),
        };

        applier.apply(&edit, &mut buffers).unwrap();
        assert_eq!(buffers.read("file:///a.rs").unwrap(), "y");
    }

    quickcheck::quickcheck! {
        fn apply_text_edit_idempotent_on_empty_content(text: String) -> bool {
            let mut content = text.clone();
            apply_text_edits(&mut content, &[]);
            content == text
        }
    }
}
