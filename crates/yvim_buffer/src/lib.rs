//! yvim_buffer — Buffer management with rope backing, options, and file I/O.

pub mod buffer;
pub mod io;
pub mod options;

pub use buffer::Buffer;
pub use io::{backup_path, detect_encoding, file_name_from_path, read_file, write_file};
pub use options::{BufferOptions, FileFormat};
