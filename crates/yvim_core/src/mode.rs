//! Editor mode types.

use serde::{Deserialize, Serialize};

/// The visual sub-mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisualMode {
    /// Character-wise visual mode (`v`).
    Char,
    /// Line-wise visual mode (`V`).
    Line,
    /// Block-wise visual mode (`<C-V>`).
    Block,
}

/// The select sub-mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SelectMode {
    /// Character-wise select mode.
    Char,
    /// Line-wise select mode.
    Line,
    /// Block-wise select mode.
    Block,
}

/// The editor mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mode {
    /// Normal mode.
    Normal,
    /// Insert mode.
    Insert,
    /// Replace mode (`R`).
    Replace,
    /// Visual mode.
    Visual(VisualMode),
    /// Select mode.
    Select(SelectMode),
    /// Command-line mode (`:`).
    CommandLine,
    /// Ex mode.
    Ex,
    /// Terminal mode.
    Terminal,
    /// Operator-pending mode (e.g. after `d`, waiting for motion).
    OperatorPending,
    /// Normal-in-insert (`<C-O>` in insert).
    InsertNormal,
    /// Visual-in-insert (`<C-O>v` in insert).
    InsertVisual,
}

impl Mode {
    /// Returns `true` if the mode is any kind of insert or replace.
    #[must_use]
    pub const fn is_inserting(&self) -> bool {
        matches!(
            self,
            Mode::Insert | Mode::Replace | Mode::InsertNormal | Mode::InsertVisual
        )
    }

    /// Returns `true` if the mode is any kind of visual.
    #[must_use]
    pub const fn is_visual(&self) -> bool {
        matches!(self, Mode::Visual(_) | Mode::InsertVisual)
    }
}
