/// A single gutter sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GitSign {
    /// One-based line number.
    pub line: usize,
    /// Visual sign type.
    pub sign_type: SignType,
    /// Priority for overlapping signs.
    pub priority: i32,
}

/// Classification of a git sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignType {
    /// New line added.
    Add,
    /// Existing line modified.
    Change,
    /// Line deleted.
    Delete,
    /// Line changed and deleted in the same hunk.
    ChangeDelete,
    /// First line deleted in a hunk.
    TopDelete,
    /// Untracked file.
    Untracked,
}

#[cfg(test)]
impl quickcheck::Arbitrary for SignType {
    fn arbitrary(g: &mut quickcheck::Gen) -> Self {
        match u8::arbitrary(g) % 6 {
            0 => SignType::Add,
            1 => SignType::Change,
            2 => SignType::Delete,
            3 => SignType::ChangeDelete,
            4 => SignType::TopDelete,
            _ => SignType::Untracked,
        }
    }
}

#[cfg(test)]
impl quickcheck::Arbitrary for GitSign {
    fn arbitrary(g: &mut quickcheck::Gen) -> Self {
        Self {
            line: usize::arbitrary(g) % 1000,
            sign_type: SignType::arbitrary(g),
            priority: i32::arbitrary(g),
        }
    }
}
