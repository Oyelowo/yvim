//! Buffer and file property types.

use serde::{Deserialize, Serialize};

/// Line ending style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileFormat {
    /// `\n`
    #[default]
    Unix,
    /// `\r\n`
    Dos,
    /// `\r`
    Mac,
}

/// Text encoding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Encoding {
    /// UTF-8.
    #[default]
    UTF8,
    /// UTF-16 big-endian.
    UTF16BE,
    /// UTF-16 little-endian.
    UTF16LE,
    /// UTF-32 big-endian.
    UTF32BE,
    /// UTF-32 little-endian.
    UTF32LE,
    /// ISO-8859-1 (Latin-1).
    Latin1,
    /// Shift JIS.
    ShiftJIS,
    /// EUC-JP.
    EUCJP,
    /// GB2312.
    GB2312,
    /// GBK.
    GBK,
    /// Big5.
    Big5,
}

/// Buffer type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BufferType {
    /// Normal file buffer.
    #[default]
    Normal,
    /// Terminal buffer.
    Terminal,
    /// Prompt buffer (e.g. for input).
    Prompt,
    /// Not backed by a file.
    Nofile,
    /// Automatically written on `:write`.
    Acwrite,
    /// Help buffer.
    Help,
    /// Quickfix / location list buffer.
    Quickfix,
}

/// How the sign column is displayed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SignColumnMode {
    /// Show only when there are signs.
    #[default]
    Auto,
    /// Always show.
    Yes,
    /// Never show.
    No,
    /// Merge with the number column.
    Number,
}

/// When concealed text is shown for the cursor line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConcealCursorMode {
    /// Never show concealed text.
    #[default]
    None,
    /// Show in Normal mode.
    Normal,
    /// Show in Visual mode.
    Visual,
    /// Show in Insert mode.
    Insert,
    /// Show in Command-line mode.
    Command,
    /// Always show concealed text.
    All,
}
