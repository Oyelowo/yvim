//! Buffer identity and metadata accessors.

use std::path::Path;
use std::time::SystemTime;

use crate::buffer::Buffer;
use crate::io;
use crate::options::{BufferOptions, FileFormat};

impl Buffer {
    /// Set the associated path and derive the display name from it.
    pub fn set_path(&mut self, path: impl AsRef<Path>) {
        let path = path.as_ref().to_path_buf();
        self.name = io::file_name_from_path(&path);
        self.path = Some(path);
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    pub fn encoding(&self) -> &str {
        &self.encoding
    }

    pub fn set_encoding(&mut self, encoding: impl Into<String>) {
        self.encoding = encoding.into();
    }

    pub fn fileformat(&self) -> FileFormat {
        self.fileformat
    }

    pub fn set_fileformat(&mut self, fileformat: FileFormat) {
        self.fileformat = fileformat;
    }

    pub fn options(&self) -> &BufferOptions {
        &self.options
    }

    pub fn options_mut(&mut self) -> &mut BufferOptions {
        &mut self.options
    }

    pub fn set_options(&mut self, options: BufferOptions) {
        self.options = options;
    }

    pub fn last_modified(&self) -> Option<SystemTime> {
        self.last_modified
    }

    pub fn set_last_modified(&mut self, time: Option<SystemTime>) {
        self.last_modified = time;
    }

    /// Update `last_modified` from the file on disk, if a path is set.
    pub fn update_last_modified(&mut self) {
        self.last_modified = self
            .path
            .as_ref()
            .and_then(|p| std::fs::metadata(p).ok())
            .and_then(|m| m.modified().ok());
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn is_modifiable(&self) -> bool {
        self.options.modifiable
    }

    pub fn is_readonly(&self) -> bool {
        self.options.readonly
    }
}
