//! Register types.

/// Type of register content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegisterType {
    Charwise,
    Linewise,
    Blockwise { width: usize },
}

/// Special register identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpecialRegister {
    Unnamed,
    SmallDelete,
    BlackHole,
    SearchPattern,
    LastCommand,
    LastInserted,
    CurrentFile,
    AlternateFile,
    Expression,
    ClipboardStar,
    ClipboardPlus,
}
