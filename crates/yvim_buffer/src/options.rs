//! Buffer-local options.

/// Options that can vary per buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferOptions {
    /// Number of spaces to use for each step of auto-indent.
    pub shiftwidth: usize,
    /// Number of spaces a tab counts for.
    pub tabstop: usize,
    /// Whether to use spaces instead of tabs.
    pub expandtab: bool,
    /// Max line length for formatting.
    pub textwidth: usize,
    /// Whether to wrap long lines.
    pub wrap: bool,
    /// File encoding.
    pub fileencoding: String,
    /// File format (line endings).
    pub fileformat: FileFormat,
    /// Whether the buffer is modifiable.
    pub modifiable: bool,
    /// Whether the buffer is read-only.
    pub readonly: bool,
    /// Whether to show line numbers.
    pub number: bool,
    /// Whether to show relative line numbers.
    pub relativenumber: bool,
}

impl Default for BufferOptions {
    fn default() -> Self {
        Self {
            shiftwidth: 4,
            tabstop: 4,
            expandtab: true,
            textwidth: 80,
            wrap: true,
            fileencoding: "utf-8".to_string(),
            fileformat: FileFormat::Unix,
            modifiable: true,
            readonly: false,
            number: true,
            relativenumber: false,
        }
    }
}

/// Line ending style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat {
    Unix,
    Dos,
    Mac,
}

impl FileFormat {
    /// Return the line ending string for this format.
    #[must_use]
    pub fn line_ending(&self) -> &'static str {
        match self {
            FileFormat::Unix => "\n",
            FileFormat::Dos => "\r\n",
            FileFormat::Mac => "\r",
        }
    }

    /// Detect the file format from a string's line endings.
    #[must_use]
    pub fn detect(text: &str) -> Self {
        if text.contains("\r\n") {
            FileFormat::Dos
        } else if text.contains('\r') {
            FileFormat::Mac
        } else {
            FileFormat::Unix
        }
    }
}

#[cfg(test)]
mod tests {
    use quickcheck::{TestResult, quickcheck};

    use super::*;

    #[test]
    fn buffer_options_defaults() {
        let opts = BufferOptions::default();
        assert_eq!(opts.shiftwidth, 4);
        assert_eq!(opts.tabstop, 4);
        assert!(opts.expandtab);
        assert_eq!(opts.textwidth, 80);
        assert!(opts.wrap);
        assert_eq!(opts.fileencoding, "utf-8");
        assert_eq!(opts.fileformat, FileFormat::Unix);
        assert!(opts.modifiable);
        assert!(!opts.readonly);
        assert!(opts.number);
        assert!(!opts.relativenumber);
    }

    #[test]
    fn buffer_options_mutation() {
        let mut opts = BufferOptions::default();
        opts.shiftwidth = 2;
        opts.tabstop = 2;
        opts.expandtab = false;
        opts.textwidth = 120;
        opts.wrap = false;
        opts.fileencoding = "utf-16".to_string();
        opts.fileformat = FileFormat::Dos;
        opts.modifiable = false;
        opts.readonly = true;
        opts.number = false;
        opts.relativenumber = true;

        assert_eq!(opts.shiftwidth, 2);
        assert_eq!(opts.tabstop, 2);
        assert!(!opts.expandtab);
        assert_eq!(opts.textwidth, 120);
        assert!(!opts.wrap);
        assert_eq!(opts.fileencoding, "utf-16");
        assert_eq!(opts.fileformat, FileFormat::Dos);
        assert!(!opts.modifiable);
        assert!(opts.readonly);
        assert!(!opts.number);
        assert!(opts.relativenumber);
    }

    #[test]
    fn buffer_options_set_and_clone() {
        let mut opts = BufferOptions::default();
        opts.shiftwidth = 8;
        let cloned = opts.clone();
        assert_eq!(opts, cloned);
        opts.shiftwidth = 4;
        assert_ne!(opts, cloned);
    }

    #[test]
    fn file_format_line_endings() {
        assert_eq!(FileFormat::Unix.line_ending(), "\n");
        assert_eq!(FileFormat::Dos.line_ending(), "\r\n");
        assert_eq!(FileFormat::Mac.line_ending(), "\r");
    }

    #[test]
    fn file_format_detect() {
        assert_eq!(FileFormat::detect("line1\nline2"), FileFormat::Unix);
        assert_eq!(FileFormat::detect("line1\r\nline2"), FileFormat::Dos);
        assert_eq!(FileFormat::detect("line1\rline2"), FileFormat::Mac);
        assert_eq!(FileFormat::detect(""), FileFormat::Unix);
        assert_eq!(FileFormat::detect("no line endings"), FileFormat::Unix);
        assert_eq!(FileFormat::detect("mixed\r\nand\nand\r"), FileFormat::Dos);
    }

    #[test]
    fn file_format_detect_only_cr() {
        assert_eq!(FileFormat::detect("\r"), FileFormat::Mac);
        assert_eq!(FileFormat::detect("a\rb\r"), FileFormat::Mac);
    }

    #[test]
    fn file_format_detect_dos_takes_precedence() {
        // When both \r\n and \r (alone) are present, Dos wins.
        assert_eq!(FileFormat::detect("a\r\nb\rc"), FileFormat::Dos);
        assert_eq!(FileFormat::detect("a\rb\r\nc"), FileFormat::Dos);
    }

    #[test]
    fn file_format_line_ending_byte_lengths() {
        assert_eq!(FileFormat::Unix.line_ending().len(), 1);
        assert_eq!(FileFormat::Dos.line_ending().len(), 2);
        assert_eq!(FileFormat::Mac.line_ending().len(), 1);
    }

    #[test]
    fn buffer_options_equality() {
        let a = BufferOptions::default();
        let b = BufferOptions::default();
        assert_eq!(a, b);

        let mut c = BufferOptions::default();
        c.shiftwidth = 42;
        assert_ne!(a, c);
    }

    #[test]
    fn buffer_options_set_all_fields() {
        let opts = BufferOptions {
            shiftwidth: 2,
            tabstop: 2,
            expandtab: false,
            textwidth: 120,
            wrap: false,
            fileencoding: "latin1".to_string(),
            fileformat: FileFormat::Mac,
            modifiable: false,
            readonly: true,
            number: false,
            relativenumber: true,
        };
        assert_eq!(opts.shiftwidth, 2);
        assert_eq!(opts.tabstop, 2);
        assert!(!opts.expandtab);
        assert_eq!(opts.textwidth, 120);
        assert!(!opts.wrap);
        assert_eq!(opts.fileencoding, "latin1");
        assert_eq!(opts.fileformat, FileFormat::Mac);
        assert!(!opts.modifiable);
        assert!(opts.readonly);
        assert!(!opts.number);
        assert!(opts.relativenumber);
    }

    // Property tests ------------------------------------------------------------

    #[test]
    fn prop_file_format_detect_is_consistent() {
        fn prop(s: String) -> bool {
            let fmt = FileFormat::detect(&s);
            // If the string contains any line ending, the detected format must
            // reflect the dominant style (Dos takes precedence over Mac).
            if s.contains("\r\n") {
                fmt == FileFormat::Dos
            } else if s.contains('\r') {
                fmt == FileFormat::Mac
            } else {
                true
            }
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_detect_after_normalization_matches_format() {
        fn prop(lines: Vec<String>, fmt_seed: u8) -> TestResult {
            // Need at least two lines so the separator is actually inserted.
            if lines.len() < 2 {
                return TestResult::discard();
            }
            // Lines must not themselves contain line-ending characters,
            // otherwise the joined result may detect a different format.
            if lines.iter().any(|l| l.contains('\n') || l.contains('\r')) {
                return TestResult::discard();
            }
            let fmt = match fmt_seed % 3 {
                0 => FileFormat::Unix,
                1 => FileFormat::Dos,
                _ => FileFormat::Mac,
            };
            let le = fmt.line_ending();
            let text = lines.join(le);
            TestResult::from_bool(FileFormat::detect(&text) == fmt)
        }
        quickcheck(prop as fn(Vec<String>, u8) -> TestResult);
    }

    #[test]
    fn prop_buffer_options_clone_equals_original() {
        fn prop(
            shiftwidth: usize,
            tabstop: usize,
            expandtab: bool,
            textwidth: usize,
            wrap: bool,
            modifiable: bool,
            readonly: bool,
            number_flags: u8,
        ) -> bool {
            let opts = BufferOptions {
                shiftwidth,
                tabstop,
                expandtab,
                textwidth,
                wrap,
                fileencoding: "utf-8".to_string(),
                fileformat: FileFormat::Unix,
                modifiable,
                readonly,
                number: number_flags & 1 != 0,
                relativenumber: number_flags & 2 != 0,
            };
            opts == opts.clone()
        }
        quickcheck(prop as fn(usize, usize, bool, usize, bool, bool, bool, u8) -> bool);
    }
}
