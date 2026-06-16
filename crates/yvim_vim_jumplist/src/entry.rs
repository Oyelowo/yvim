//! Jump entry type.

/// A single jump entry: buffer + position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jump {
    pub buffer_id: u64,
    pub line: usize,
    pub col: usize,
}

#[cfg(test)]
impl quickcheck::Arbitrary for Jump {
    fn arbitrary(g: &mut quickcheck::Gen) -> Self {
        Self {
            buffer_id: u64::arbitrary(g) % 4,
            line: usize::arbitrary(g) % 32,
            col: usize::arbitrary(g) % 16,
        }
    }
}
