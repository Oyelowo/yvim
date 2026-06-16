use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeBound {
    /// `.` — current line.
    Current,
    /// `$` — last line.
    Last,
    /// Absolute 1-based line number.
    Absolute(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeSpec {
    /// `%` — whole buffer.
    Whole,
    /// A single line or a line range (`1`, `1,5`, `.,$`).
    Range(RangeBound, RangeBound),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExCommand {
    /// :w[rite] [path]
    Write { path: Option<PathBuf> },
    /// :wq — write and quit
    WriteQuit { force: bool },
    /// :q[uit] [!]
    Quit { force: bool },
    /// :e[dit] [path]
    Edit { path: Option<PathBuf> },
    /// :sp[lit] [path]
    Split { path: Option<PathBuf> },
    /// :vs[plit] [path]
    VSplit { path: Option<PathBuf> },
    /// :bd[elete] [n] | :bunload | :bwipeout
    BufferDelete { id: Option<u64>, force: bool },
    /// :bn[ext]
    BufferNext,
    /// :bp[revious]
    BufferPrevious,
    /// :set option[=value]
    Set {
        option: String,
        value: Option<String>,
    },
    /// :number / :nonumber / :nu / :nonu
    SetNumber(bool),
    /// :relativenumber / :norelativenumber
    SetRelativeNumber(bool),
    /// :vs / :vsp (alias for vsplit)
    /// :s / :sp (alias for split)
    /// :buffers / :ls — list buffers
    Buffers,
    /// :marks — list marks
    Marks,
    /// :jumps — list jumps
    Jumps,
    /// :registers — list registers
    Registers,
    /// :pwd — print working directory
    Pwd,
    /// :undolist — list undo branches
    Undolist,
    /// :cd [dir] — change directory
    Cd { path: Option<PathBuf> },
    /// :noh — no highlight
    NoHighlight,
    /// :[range]d[elete]
    Delete { range: RangeSpec },
    /// :[range]s[ubstitute]/pattern/replacement/flags
    Substitute {
        range: RangeSpec,
        pattern: String,
        replacement: String,
        flags: yvim_vim_search::SubstituteFlags,
    },
    /// Unknown / no-op
    NoOp,
    /// Parse error representation
    Unknown(String),
}
