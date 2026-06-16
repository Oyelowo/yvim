#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Insert,
    Replace,
    Visual(VisualMode),
    Select(SelectMode),
    CommandLine,
    Ex,
    Terminal,
    OperatorPending,
    InsertNormal, // C-o in insert mode
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualMode {
    Char,
    Line,
    Block,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode {
    Char,
    Line,
    Block,
}
impl Mode {
    pub fn is_inserting(&self) -> bool {
        matches!(self, Mode::Insert | Mode::Replace | Mode::InsertNormal)
    }

    pub fn is_visual(&self) -> bool {
        matches!(self, Mode::Visual(_) | Mode::Select(_))
    }

    pub fn is_normal(&self) -> bool {
        matches!(self, Mode::Normal)
    }

    pub fn is_command_line(&self) -> bool {
        matches!(self, Mode::CommandLine | Mode::Ex)
    }

    pub fn visual_mode(&self) -> Option<VisualMode> {
        match self {
            Mode::Visual(v) => Some(*v),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Mode::Normal => "NORMAL",
            Mode::Insert => "INSERT",
            Mode::Replace => "REPLACE",
            Mode::Visual(VisualMode::Char) => "VISUAL",
            Mode::Visual(VisualMode::Line) => "V-LINE",
            Mode::Visual(VisualMode::Block) => "V-BLOCK",
            Mode::Select(_) => "SELECT",
            Mode::CommandLine => "COMMAND",
            Mode::Ex => "EX",
            Mode::Terminal => "TERMINAL",
            Mode::OperatorPending => "OPERATOR-PENDING",
            Mode::InsertNormal => "INSERT-NORMAL",
        }
    }

    pub fn short_name(&self) -> &'static str {
        match self {
            Mode::Normal => "N",
            Mode::Insert => "I",
            Mode::Replace => "R",
            Mode::Visual(VisualMode::Char) => "V",
            Mode::Visual(VisualMode::Line) => "VL",
            Mode::Visual(VisualMode::Block) => "VB",
            Mode::Select(_) => "S",
            Mode::CommandLine => "C",
            Mode::Ex => "E",
            Mode::Terminal => "T",
            Mode::OperatorPending => "O",
            Mode::InsertNormal => "IN",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_modes_are_classified_correctly() {
        let modes = [
            (Mode::Normal, false, false, true, false, None),
            (Mode::Insert, true, false, false, false, None),
            (Mode::Replace, true, false, false, false, None),
            (
                Mode::Visual(VisualMode::Char),
                false,
                true,
                false,
                false,
                Some(VisualMode::Char),
            ),
            (
                Mode::Visual(VisualMode::Line),
                false,
                true,
                false,
                false,
                Some(VisualMode::Line),
            ),
            (
                Mode::Visual(VisualMode::Block),
                false,
                true,
                false,
                false,
                Some(VisualMode::Block),
            ),
            (
                Mode::Select(SelectMode::Char),
                false,
                true,
                false,
                false,
                None,
            ),
            (
                Mode::Select(SelectMode::Line),
                false,
                true,
                false,
                false,
                None,
            ),
            (
                Mode::Select(SelectMode::Block),
                false,
                true,
                false,
                false,
                None,
            ),
            (Mode::CommandLine, false, false, false, true, None),
            (Mode::Ex, false, false, false, true, None),
            (Mode::Terminal, false, false, false, false, None),
            (Mode::OperatorPending, false, false, false, false, None),
            (Mode::InsertNormal, true, false, false, false, None),
        ];
        for (mode, inserting, visual, normal, cmd, vmode) in modes {
            assert_eq!(
                mode.is_inserting(),
                inserting,
                "is_inserting for {:?}",
                mode
            );
            assert_eq!(mode.is_visual(), visual, "is_visual for {:?}", mode);
            assert_eq!(mode.is_normal(), normal, "is_normal for {:?}", mode);
            assert_eq!(
                mode.is_command_line(),
                cmd,
                "is_command_line for {:?}",
                mode
            );
            assert_eq!(mode.visual_mode(), vmode, "visual_mode for {:?}", mode);
        }
    }

    #[test]
    fn names_are_nonempty() {
        let modes = all_modes();
        let names: std::collections::HashSet<_> = modes.iter().map(|m| m.name()).collect();
        // Select sub-modes intentionally share the same display name.
        assert_eq!(names.len(), 12);
        for name in names {
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn short_names_are_nonempty() {
        let modes = all_modes();
        let names: std::collections::HashSet<_> = modes.iter().map(|m| m.short_name()).collect();
        // Select sub-modes intentionally share the same short name.
        assert_eq!(names.len(), 12);
        for name in names {
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn visual_submode_names_are_distinct() {
        let names: std::collections::HashSet<_> = [
            Mode::Visual(VisualMode::Char),
            Mode::Visual(VisualMode::Line),
            Mode::Visual(VisualMode::Block),
        ]
        .iter()
        .map(|m| m.name())
        .collect();
        assert_eq!(names.len(), 3);
        let short_names: std::collections::HashSet<_> = [
            Mode::Visual(VisualMode::Char),
            Mode::Visual(VisualMode::Line),
            Mode::Visual(VisualMode::Block),
        ]
        .iter()
        .map(|m| m.short_name())
        .collect();
        assert_eq!(short_names.len(), 3);
    }

    fn all_modes() -> Vec<Mode> {
        vec![
            Mode::Normal,
            Mode::Insert,
            Mode::Replace,
            Mode::Visual(VisualMode::Char),
            Mode::Visual(VisualMode::Line),
            Mode::Visual(VisualMode::Block),
            Mode::Select(SelectMode::Char),
            Mode::Select(SelectMode::Line),
            Mode::Select(SelectMode::Block),
            Mode::CommandLine,
            Mode::Ex,
            Mode::Terminal,
            Mode::OperatorPending,
            Mode::InsertNormal,
        ]
    }

    quickcheck::quickcheck! {
        fn name_never_empty(mode: u8) -> bool {
            let mode = mode_from_u8(mode);
            !mode.name().is_empty()
        }

        fn short_name_never_empty(mode: u8) -> bool {
            let mode = mode_from_u8(mode);
            !mode.short_name().is_empty()
        }

        fn visual_consistency(mode: u8) -> bool {
            let mode = mode_from_u8(mode);
            mode.is_visual()
                == matches!(mode, Mode::Visual(_) | Mode::Select(_))
        }

        fn inserting_consistency(mode: u8) -> bool {
            let mode = mode_from_u8(mode);
            mode.is_inserting()
                == matches!(mode, Mode::Insert | Mode::Replace | Mode::InsertNormal)
        }

        fn normal_consistency(mode: u8) -> bool {
            let mode = mode_from_u8(mode);
            mode.is_normal() == matches!(mode, Mode::Normal)
        }

        fn command_line_consistency(mode: u8) -> bool {
            let mode = mode_from_u8(mode);
            mode.is_command_line()
                == matches!(mode, Mode::CommandLine | Mode::Ex)
        }

        fn visual_mode_returns_variant(mode: u8) -> bool {
            let mode = mode_from_u8(mode);
            matches!(mode, Mode::Visual(v) if Some(v) == mode.visual_mode())
                || (mode.visual_mode().is_none() && !matches!(mode, Mode::Visual(_)))
        }
    }

    fn mode_from_u8(n: u8) -> Mode {
        match n % 14 {
            0 => Mode::Normal,
            1 => Mode::Insert,
            2 => Mode::Replace,
            3 => Mode::Visual(VisualMode::Char),
            4 => Mode::Visual(VisualMode::Line),
            5 => Mode::Visual(VisualMode::Block),
            6 => Mode::Select(SelectMode::Char),
            7 => Mode::Select(SelectMode::Line),
            8 => Mode::Select(SelectMode::Block),
            9 => Mode::CommandLine,
            10 => Mode::Ex,
            11 => Mode::Terminal,
            12 => Mode::OperatorPending,
            _ => Mode::InsertNormal,
        }
    }
}
