/// Vim operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Change,
    Delete,
    Yank,
    ShiftRight,
    ShiftLeft,
    Indent,
    UpperCase,
    LowerCase,
    SwapCase,
    Filter,
    Format,
    FormatKeepCursor,
    Join,
    JoinNoSpace,
    Fold,
    FoldOpen,
    FoldClose,
    AddSurround { target: char },
    DeleteSurround { target: char },
    ChangeSurround { old: char, new: char },
}

impl Operator {
    pub fn is_linewise(&self) -> bool {
        matches!(
            self,
            Operator::ShiftRight
                | Operator::ShiftLeft
                | Operator::Indent
                | Operator::Filter
                | Operator::Format
                | Operator::FormatKeepCursor
                | Operator::Join
                | Operator::JoinNoSpace
                | Operator::Fold
                | Operator::FoldOpen
                | Operator::FoldClose
        )
    }

    pub fn name(&self) -> &'static str {
        match self {
            Operator::Change => "change",
            Operator::Delete => "delete",
            Operator::Yank => "yank",
            Operator::ShiftRight => ">",
            Operator::ShiftLeft => "<",
            Operator::Indent => "=",
            Operator::UpperCase => "gU",
            Operator::LowerCase => "gu",
            Operator::SwapCase => "g~",
            Operator::Filter => "!",
            Operator::Format => "gq",
            Operator::FormatKeepCursor => "gw",
            Operator::Join => "J",
            Operator::JoinNoSpace => "gJ",
            Operator::Fold => "zf",
            Operator::FoldOpen => "zo",
            Operator::FoldClose => "zc",
            Operator::AddSurround { .. } => "ys",
            Operator::DeleteSurround { .. } => "ds",
            Operator::ChangeSurround { .. } => "cs",
        }
    }
}
/// Pending operator state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorPendingState {
    pub operator: Operator,
    pub count: usize,
    pub register: Option<char>,
}
/// Text object specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextObject {
    Word {
        inner: bool,
    },
    BigWord {
        inner: bool,
    },
    Sentence {
        inner: bool,
    },
    Paragraph {
        inner: bool,
    },
    Bracket {
        open: char,
        close: char,
        inner: bool,
    },
    Quote {
        quote: char,
        inner: bool,
    },
    Tag {
        inner: bool,
    },
    Function {
        inner: bool,
    },
    Class {
        inner: bool,
    },
    Call {
        inner: bool,
    },
    Comment {
        inner: bool,
    },
    Block {
        inner: bool,
    },
    Conditional {
        inner: bool,
    },
    Loop {
        inner: bool,
    },
}

/// Motion result: destination range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionResult {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub inclusive: bool,
    pub linewise: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linewise_operators_are_detected() {
        let linewise = [
            Operator::ShiftRight,
            Operator::ShiftLeft,
            Operator::Indent,
            Operator::Filter,
            Operator::Format,
            Operator::FormatKeepCursor,
            Operator::Join,
            Operator::JoinNoSpace,
            Operator::Fold,
            Operator::FoldOpen,
            Operator::FoldClose,
        ];
        for op in linewise {
            assert!(op.is_linewise(), "{:?} should be linewise", op);
        }
    }

    #[test]
    fn non_linewise_operators_are_not_detected() {
        let non_linewise = [
            Operator::Change,
            Operator::Delete,
            Operator::Yank,
            Operator::UpperCase,
            Operator::LowerCase,
            Operator::SwapCase,
            Operator::AddSurround { target: '"' },
            Operator::DeleteSurround { target: '"' },
            Operator::ChangeSurround {
                old: '"',
                new: '\'',
            },
        ];
        for op in non_linewise {
            assert!(!op.is_linewise(), "{:?} should not be linewise", op);
        }
    }

    #[test]
    fn operator_names_are_nonempty() {
        let ops = all_operators();
        for op in ops {
            assert!(!op.name().is_empty(), "{:?} has empty name", op);
        }
    }

    #[test]
    fn motion_result_defaults_to_zero() {
        let r = MotionResult {
            start_line: 0,
            start_col: 0,
            end_line: 0,
            end_col: 0,
            inclusive: false,
            linewise: false,
        };
        assert!(!r.inclusive);
        assert!(!r.linewise);
    }

    fn all_operators() -> Vec<Operator> {
        vec![
            Operator::Change,
            Operator::Delete,
            Operator::Yank,
            Operator::ShiftRight,
            Operator::ShiftLeft,
            Operator::Indent,
            Operator::UpperCase,
            Operator::LowerCase,
            Operator::SwapCase,
            Operator::Filter,
            Operator::Format,
            Operator::FormatKeepCursor,
            Operator::Join,
            Operator::JoinNoSpace,
            Operator::Fold,
            Operator::FoldOpen,
            Operator::FoldClose,
            Operator::AddSurround { target: '"' },
            Operator::DeleteSurround { target: '"' },
            Operator::ChangeSurround {
                old: '"',
                new: '\'',
            },
        ]
    }

    quickcheck::quickcheck! {
        fn name_never_empty(idx: u8) -> bool {
            !operator_from_u8(idx).name().is_empty()
        }

        fn linewise_consistency(idx: u8) -> bool {
            let op = operator_from_u8(idx);
            let expected = matches!(
                op,
                Operator::ShiftRight
                    | Operator::ShiftLeft
                    | Operator::Indent
                    | Operator::Filter
                    | Operator::Format
                    | Operator::FormatKeepCursor
                    | Operator::Join
                    | Operator::JoinNoSpace
                    | Operator::Fold
                    | Operator::FoldOpen
                    | Operator::FoldClose
            );
            op.is_linewise() == expected
        }
    }

    fn operator_from_u8(n: u8) -> Operator {
        match n % 20 {
            0 => Operator::Change,
            1 => Operator::Delete,
            2 => Operator::Yank,
            3 => Operator::ShiftRight,
            4 => Operator::ShiftLeft,
            5 => Operator::Indent,
            6 => Operator::UpperCase,
            7 => Operator::LowerCase,
            8 => Operator::SwapCase,
            9 => Operator::Filter,
            10 => Operator::Format,
            11 => Operator::FormatKeepCursor,
            12 => Operator::Join,
            13 => Operator::JoinNoSpace,
            14 => Operator::Fold,
            15 => Operator::FoldOpen,
            16 => Operator::FoldClose,
            17 => Operator::AddSurround { target: '"' },
            18 => Operator::DeleteSurround { target: '"' },
            _ => Operator::ChangeSurround {
                old: '"',
                new: '\'',
            },
        }
    }
}
