use crate::mode::*;
/// Visual selection state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisualSelection {
    pub anchor_line: usize,
    pub anchor_col: usize,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub mode: VisualMode,
}

impl VisualSelection {
    pub fn new(line: usize, col: usize, mode: VisualMode) -> Self {
        Self {
            anchor_line: line,
            anchor_col: col,
            cursor_line: line,
            cursor_col: col,
            mode,
        }
    }

    pub fn normalized(&self) -> (usize, usize, usize, usize) {
        let (sl, el, sc, ec) = match self.mode {
            VisualMode::Char | VisualMode::Block => {
                if self.anchor_line < self.cursor_line
                    || (self.anchor_line == self.cursor_line && self.anchor_col <= self.cursor_col)
                {
                    (
                        self.anchor_line,
                        self.cursor_line,
                        self.anchor_col,
                        self.cursor_col,
                    )
                } else {
                    (
                        self.cursor_line,
                        self.anchor_line,
                        self.cursor_col,
                        self.anchor_col,
                    )
                }
            }
            VisualMode::Line => {
                if self.anchor_line <= self.cursor_line {
                    (self.anchor_line, self.cursor_line, 0, usize::MAX)
                } else {
                    (self.cursor_line, self.anchor_line, 0, usize::MAX)
                }
            }
        };
        (sl, el, sc, ec)
    }

    pub fn is_single_line(&self) -> bool {
        self.anchor_line == self.cursor_line
    }

    pub fn update_cursor(&mut self, line: usize, col: usize) {
        self.cursor_line = line;
        self.cursor_col = col;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_initializes_cursor_to_anchor() {
        let sel = VisualSelection::new(10, 5, VisualMode::Char);
        assert_eq!(sel.anchor_line, 10);
        assert_eq!(sel.anchor_col, 5);
        assert_eq!(sel.cursor_line, 10);
        assert_eq!(sel.cursor_col, 5);
        assert_eq!(sel.mode, VisualMode::Char);
    }

    #[test]
    fn update_cursor_only_changes_cursor() {
        let mut sel = VisualSelection::new(1, 2, VisualMode::Char);
        sel.update_cursor(3, 4);
        assert_eq!(sel.anchor_line, 1);
        assert_eq!(sel.anchor_col, 2);
        assert_eq!(sel.cursor_line, 3);
        assert_eq!(sel.cursor_col, 4);
    }

    #[test]
    fn is_single_line_matches_cursor_lines() {
        let mut sel = VisualSelection::new(5, 0, VisualMode::Char);
        assert!(sel.is_single_line());
        sel.update_cursor(5, 10);
        assert!(sel.is_single_line());
        sel.update_cursor(6, 0);
        assert!(!sel.is_single_line());
    }

    #[test]
    fn normalized_char_forward() {
        let sel = VisualSelection::new(1, 2, VisualMode::Char);
        let mut s = sel.clone();
        s.update_cursor(3, 5);
        assert_eq!(s.normalized(), (1, 3, 2, 5));
    }

    #[test]
    fn normalized_char_backward() {
        let sel = VisualSelection::new(3, 5, VisualMode::Char);
        let mut s = sel.clone();
        s.update_cursor(1, 2);
        assert_eq!(s.normalized(), (1, 3, 2, 5));
    }

    #[test]
    fn normalized_char_same_line_backward_col() {
        let mut sel = VisualSelection::new(1, 10, VisualMode::Char);
        sel.update_cursor(1, 3);
        assert_eq!(sel.normalized(), (1, 1, 3, 10));
    }

    #[test]
    fn normalized_line_forward() {
        let sel = VisualSelection::new(2, 5, VisualMode::Line);
        let mut s = sel.clone();
        s.update_cursor(4, 1);
        assert_eq!(s.normalized(), (2, 4, 0, usize::MAX));
    }

    #[test]
    fn normalized_line_backward() {
        let sel = VisualSelection::new(4, 5, VisualMode::Line);
        let mut s = sel.clone();
        s.update_cursor(2, 1);
        assert_eq!(s.normalized(), (2, 4, 0, usize::MAX));
    }

    #[test]
    fn normalized_block() {
        let sel = VisualSelection::new(1, 2, VisualMode::Block);
        let mut s = sel.clone();
        s.update_cursor(3, 5);
        assert_eq!(s.normalized(), (1, 3, 2, 5));
    }

    quickcheck::quickcheck! {
        fn normalized_sorts_lines(al: usize, ac: usize, cl: usize, cc: usize, mode: u8) -> bool {
            let mode = match mode % 3 {
                0 => VisualMode::Char,
                1 => VisualMode::Line,
                _ => VisualMode::Block,
            };
            let mut sel = VisualSelection::new(al, ac, mode);
            sel.update_cursor(cl, cc);
            let (sl, el, _sc, _ec) = sel.normalized();
            sl <= el
        }

        fn line_mode_end_col_is_max(al: usize, cl: usize) -> bool {
            let mut sel = VisualSelection::new(al, 123, VisualMode::Line);
            sel.update_cursor(cl, 456);
            let (_sl, _el, _sc, ec) = sel.normalized();
            ec == usize::MAX
        }

        fn update_cursor_preserves_anchor(al: usize, ac: usize, cl: usize, cc: usize) -> bool {
            let mut sel = VisualSelection::new(al, ac, VisualMode::Char);
            sel.update_cursor(cl, cc);
            sel.anchor_line == al && sel.anchor_col == ac
                && sel.cursor_line == cl && sel.cursor_col == cc
        }

        fn single_line_consistent(al: usize, ac: usize, cl: usize, cc: usize) -> bool {
            let mut sel = VisualSelection::new(al, ac, VisualMode::Char);
            sel.update_cursor(cl, cc);
            sel.is_single_line() == (al == cl)
        }
    }
}
