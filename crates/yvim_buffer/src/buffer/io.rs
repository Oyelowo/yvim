//! Buffer file I/O operations.

use std::io::{self, Error, ErrorKind};
use std::path::Path;

use crate::buffer::Buffer;
use crate::options::FileFormat;
use yvim_core::BufferType;

impl Buffer {
    /// Load a buffer from a file.
    ///
    /// If the path does not exist, an empty buffer is created with the path
    /// already set.
    pub fn from_file(id: u64, path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let (content, encoding) = if path.exists() {
            crate::io::read_file(path)?
        } else {
            (String::new(), "utf-8".to_string())
        };
        let rope = yvim_rope::Rope::from_str(&content);
        let name = crate::io::file_name_from_path(path);
        let fileformat = FileFormat::detect(&content);
        let last_modified = std::fs::metadata(path).ok().and_then(|m| m.modified().ok());
        Ok(Self {
            id,
            rope,
            path: Some(path.to_path_buf()),
            dirty: false,
            name,
            options: Default::default(),
            encoding,
            fileformat,
            last_modified,
            buffer_type: BufferType::Normal,
        })
    }

    /// Save the buffer to its associated path.
    ///
    /// On success the buffer is marked clean and its `last_modified` timestamp
    /// is refreshed from disk.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer has no path or if writing fails.
    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "no path set"))?;
        let text = self.rope.to_string();
        let normalized = match self.fileformat {
            FileFormat::Unix => text.replace("\r\n", "\n").replace('\r', "\n"),
            FileFormat::Dos => text
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\n', "\r\n"),
            FileFormat::Mac => text.replace("\r\n", "\r").replace('\n', "\r"),
        };
        crate::io::write_file(path, &normalized, &self.encoding)?;
        self.dirty = false;
        self.update_last_modified();
        Ok(())
    }

    /// Reload the buffer from its associated path.
    ///
    /// # Errors
    ///
    /// Returns an error if no path is set or if reading fails.
    pub fn reload(&mut self) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "no path set"))?;
        let (content, encoding) = crate::io::read_file(path)?;
        self.rope = yvim_rope::Rope::from_str(&content);
        self.encoding = encoding;
        self.fileformat = FileFormat::detect(&content);
        self.update_last_modified();
        self.dirty = false;
        Ok(())
    }
}
