//! Cursor appearance and state.

/// Cursor appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorShape {
    Block,
    Line,
    Underline,
    BlockOutline,
}

/// Current cursor state to render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CursorState {
    pub row: usize,
    pub col: usize,
    pub shape: CursorShape,
    pub blink: bool,
    pub visible: bool,
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            shape: CursorShape::Block,
            blink: false,
            visible: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_shape_variants_are_distinct() {
        assert_ne!(CursorShape::Block, CursorShape::Line);
        assert_ne!(CursorShape::Block, CursorShape::Underline);
        assert_ne!(CursorShape::Block, CursorShape::BlockOutline);
        assert_ne!(CursorShape::Line, CursorShape::Underline);
        assert_ne!(CursorShape::Line, CursorShape::BlockOutline);
        assert_ne!(CursorShape::Underline, CursorShape::BlockOutline);
    }

    #[test]
    fn cursor_state_default_values() {
        let c = CursorState::default();
        assert_eq!(c.row, 0);
        assert_eq!(c.col, 0);
        assert_eq!(c.shape, CursorShape::Block);
        assert!(!c.blink);
        assert!(c.visible);
    }

    #[test]
    fn cursor_state_can_be_mutated() {
        let mut c = CursorState::default();
        c.row = 5;
        c.col = 10;
        c.shape = CursorShape::Line;
        c.blink = true;
        c.visible = false;
        assert_eq!(c.row, 5);
        assert_eq!(c.col, 10);
        assert_eq!(c.shape, CursorShape::Line);
        assert!(c.blink);
        assert!(!c.visible);
    }

    #[test]
    fn cursor_state_equality_and_copy() {
        let a = CursorState {
            row: 1,
            col: 2,
            shape: CursorShape::Underline,
            blink: true,
            visible: false,
        };
        let b = a;
        assert_eq!(a, b);
        let c = a;
        assert_eq!(a, c);
    }
}
