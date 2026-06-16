//! Visual attributes for terminal cells.

use bitflags::bitflags;
use serde::{Deserialize, Serialize};

bitflags! {
    /// Visual attributes for a terminal cell.
    ///
    /// The underlying storage is a `u32` to leave room for additional terminal
    /// attributes without overflowing the bit mask.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(transparent)]
    pub struct CellAttributes: u32 {
        /// Bold text.
        const BOLD = 1 << 0;
        /// Italic text.
        const ITALIC = 1 << 1;
        /// Underlined text.
        const UNDERLINE = 1 << 2;
        /// Curly underline.
        const UNDERCURL = 1 << 3;
        /// Strikethrough.
        const STRIKETHROUGH = 1 << 4;
        /// Reversed foreground / background.
        const REVERSE = 1 << 5;
        /// Blinking text.
        const BLINK = 1 << 6;
        /// Dim text.
        const DIM = 1 << 7;
        /// Superscript.
        const SUPERSCRIPT = 1 << 8;
        /// Subscript.
        const SUBSCRIPT = 1 << 9;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combine_attributes() {
        let attrs = CellAttributes::BOLD | CellAttributes::ITALIC | CellAttributes::UNDERLINE;
        assert!(attrs.contains(CellAttributes::BOLD));
        assert!(attrs.contains(CellAttributes::ITALIC));
        assert!(attrs.contains(CellAttributes::UNDERLINE));
        assert!(!attrs.contains(CellAttributes::REVERSE));
    }

    #[test]
    fn toggle_attributes() {
        let mut attrs = CellAttributes::empty();
        attrs |= CellAttributes::BOLD;
        assert!(attrs.contains(CellAttributes::BOLD));
        attrs &= !CellAttributes::BOLD;
        assert!(!attrs.contains(CellAttributes::BOLD));
    }

    #[test]
    fn all_defined_flags_fit_in_u32() {
        let all = CellAttributes::all();
        assert!(!all.is_empty());
        // The highest defined flag is bit 9; ensure we can represent it.
        assert!(all.bits() >= (1 << 9));
    }

    #[test]
    fn serde_roundtrip_for_arbitrary_bits() {
        fn prop(bits: u32) -> bool {
            let attrs = CellAttributes::from_bits_truncate(bits);
            let json = serde_json::to_string(&attrs).unwrap();
            let decoded: CellAttributes = serde_json::from_str(&json).unwrap();
            decoded == attrs
        }
        quickcheck::quickcheck(prop as fn(u32) -> bool);
    }

    #[test]
    fn union_contains_operands() {
        fn prop(a: u32, b: u32) -> bool {
            let lhs = CellAttributes::from_bits_truncate(a);
            let rhs = CellAttributes::from_bits_truncate(b);
            let union = lhs | rhs;
            union.contains(lhs) && union.contains(rhs)
        }
        quickcheck::quickcheck(prop as fn(u32, u32) -> bool);
    }

    #[test]
    fn intersection_is_subset() {
        fn prop(a: u32, b: u32) -> bool {
            let lhs = CellAttributes::from_bits_truncate(a);
            let rhs = CellAttributes::from_bits_truncate(b);
            let inter = lhs & rhs;
            lhs.contains(inter) && rhs.contains(inter)
        }
        quickcheck::quickcheck(prop as fn(u32, u32) -> bool);
    }

    #[test]
    fn complement_and_union_make_all() {
        fn prop(bits: u32) -> bool {
            let attrs = CellAttributes::from_bits_truncate(bits);
            (attrs | !attrs) == CellAttributes::all()
        }
        quickcheck::quickcheck(prop as fn(u32) -> bool);
    }

    #[test]
    fn empty_and_all_identities() {
        fn prop(bits: u32) -> bool {
            let attrs = CellAttributes::from_bits_truncate(bits);
            (attrs | CellAttributes::empty()) == attrs && (attrs & CellAttributes::all()) == attrs
        }
        quickcheck::quickcheck(prop as fn(u32) -> bool);
    }
}
