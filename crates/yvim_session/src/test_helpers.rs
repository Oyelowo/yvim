//! Test helpers: `quickcheck::Arbitrary` implementations for session types.

#![allow(missing_docs)]

use quickcheck::{Arbitrary, Gen};

use crate::buffer::{BufferState, CursorState};
use crate::jumplist::{JumpState, JumplistState};
use crate::mark::MarkState;
use crate::register::RegisterState;
use crate::state::SessionState;
use crate::window::{LayoutNodeState, TabpageState, WindowOptionsState, WindowState};

fn choose_char(g: &mut Gen, choices: &[char]) -> char {
    *g.choose(choices).unwrap_or(&choices[0])
}

impl Arbitrary for CursorState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            line: usize::arbitrary(g),
            col: usize::arbitrary(g),
            col_display: usize::arbitrary(g),
        }
    }
}

impl Arbitrary for BufferState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            id: u64::arbitrary(g),
            path: Option::<String>::arbitrary(g),
            name: String::arbitrary(g),
            cursor: CursorState::arbitrary(g),
            top_line: usize::arbitrary(g),
            left_col: usize::arbitrary(g),
            modified: bool::arbitrary(g),
            encoding: String::arbitrary(g),
            fileformat: g.choose(&["unix", "dos", "mac", ""]).unwrap().to_string(),
            text: String::arbitrary(g),
        }
    }
}

impl Arbitrary for WindowOptionsState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            wrap: bool::arbitrary(g),
            linebreak: bool::arbitrary(g),
            number: bool::arbitrary(g),
            relativenumber: bool::arbitrary(g),
            cursorline: bool::arbitrary(g),
            cursorcolumn: bool::arbitrary(g),
            list: bool::arbitrary(g),
            spell: bool::arbitrary(g),
            foldenable: bool::arbitrary(g),
        }
    }
}

impl Arbitrary for WindowState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            id: u64::arbitrary(g),
            buffer_id: u64::arbitrary(g),
            x: usize::arbitrary(g),
            y: usize::arbitrary(g),
            width: usize::arbitrary(g),
            height: usize::arbitrary(g),
            cursor: CursorState::arbitrary(g),
            top_line: usize::arbitrary(g),
            left_col: usize::arbitrary(g),
            options: WindowOptionsState::arbitrary(g),
            is_float: bool::arbitrary(g),
        }
    }
}

impl Arbitrary for LayoutNodeState {
    fn arbitrary(g: &mut Gen) -> Self {
        let size = g.size();
        if size <= 1 {
            return Self::Leaf(u64::arbitrary(g));
        }

        let kind = g.choose(&[0, 1]).unwrap_or(&0);
        if *kind == 0 {
            Self::Leaf(u64::arbitrary(g))
        } else {
            let direction = g.choose(&["horizontal", "vertical"]).unwrap().to_string();
            // Keep the ratio finite and within a sensible range.
            let ratio = (u64::arbitrary(g) % 100) as f64 / 100.0;
            let mut child_gen = Gen::new(size / 2);
            Self::Split {
                direction,
                ratio,
                left: Box::new(Self::arbitrary(&mut child_gen)),
                right: Box::new(Self::arbitrary(&mut child_gen)),
            }
        }
    }
}

impl Arbitrary for TabpageState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            id: u64::arbitrary(g),
            current_window: u64::arbitrary(g),
            width: usize::arbitrary(g),
            height: usize::arbitrary(g),
            windows: Vec::<WindowState>::arbitrary(g),
            layout: LayoutNodeState::arbitrary(g),
        }
    }
}

impl Arbitrary for RegisterState {
    fn arbitrary(g: &mut Gen) -> Self {
        let reg_type = g
            .choose(&["charwise", "linewise", "blockwise", "unknown"])
            .unwrap()
            .to_string();
        let block_width = if reg_type == "blockwise" {
            Some(usize::arbitrary(g))
        } else {
            Option::<usize>::arbitrary(g)
        };
        let name = choose_char(
            g,
            &[
                '"', '-', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'z', 'A',
                ':', '.', '%', '#', '=', '/', '*', '+',
            ],
        );
        Self {
            name,
            content: String::arbitrary(g),
            reg_type,
            block_width,
        }
    }
}

impl Arbitrary for MarkState {
    fn arbitrary(g: &mut Gen) -> Self {
        let global = bool::arbitrary(g);
        let name = if global {
            choose_char(g, &['A', 'B', 'Z'])
        } else {
            choose_char(g, &['a', 'b', 'z'])
        };
        Self {
            name,
            buffer_id: u64::arbitrary(g),
            line: usize::arbitrary(g),
            col: usize::arbitrary(g),
            global,
        }
    }
}

impl Arbitrary for JumpState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            buffer_id: u64::arbitrary(g),
            line: usize::arbitrary(g),
            col: usize::arbitrary(g),
        }
    }
}

impl Arbitrary for JumplistState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            window_id: u64::arbitrary(g),
            jumps: Vec::<JumpState>::arbitrary(g),
            current: usize::arbitrary(g),
        }
    }
}

impl Arbitrary for SessionState {
    fn arbitrary(g: &mut Gen) -> Self {
        Self {
            version: u32::arbitrary(g),
            created_at: String::arbitrary(g),
            current_directory: String::arbitrary(g),
            current_tab: usize::arbitrary(g),
            buffers: Vec::<BufferState>::arbitrary(g),
            tabpages: Vec::<TabpageState>::arbitrary(g),
            registers: Vec::<RegisterState>::arbitrary(g),
            marks: Vec::<MarkState>::arbitrary(g),
            jumplists: Vec::<JumplistState>::arbitrary(g),
        }
    }
}
